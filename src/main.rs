use std::env;
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use margaret::audit_project;
use margaret::report::{render_summary, write_report};

fn main() {
    if let Err((exit_code, message)) = run() {
        eprintln!("margaret: {message}");
        process::exit(exit_code);
    }
}

fn run() -> Result<(), (i32, String)> {
    let mut args = env::args_os();
    let _program = args.next();
    if args.next().is_some() {
        return Err((
            2,
            "this command takes no arguments; run it from the project root".to_owned(),
        ));
    }

    let root = env::current_dir().map_err(|error| (1, error.to_string()))?;
    let date = utc_date().map_err(|error| (1, error))?;
    let report = audit_project(&root).map_err(|error| (1, error.to_string()))?;
    let report_path =
        write_report(&root, &date, &report).map_err(|error| (1, error.to_string()))?;

    println!("{}", render_summary(&report, &report_path));
    Ok(())
}

fn utc_date() -> Result<String, String> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?;
    Ok(utc_date_from_epoch_days(duration.as_secs() / 86_400))
}

fn utc_date_from_epoch_days(epoch_days: u64) -> String {
    let shifted_days = epoch_days as i64 + 719_468;
    let era = (if shifted_days >= 0 {
        shifted_days
    } else {
        shifted_days - 146_096
    }) / 146_097;
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::utc_date_from_epoch_days;

    #[test]
    fn utc_date_formats_epoch_day() {
        assert_eq!(utc_date_from_epoch_days(0), "1970-01-01");
    }

    #[test]
    fn utc_date_handles_leap_day() {
        assert_eq!(utc_date_from_epoch_days(11_016), "2000-02-29");
    }
}
