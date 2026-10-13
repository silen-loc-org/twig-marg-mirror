use std::path::Path;

use crate::lexer::{tokenize, Token, TokenKind};
use crate::{
    physical_line_count, FileMetric, FunctionMetric, LintSuppression, SuppressionMechanism,
    UnderscoreBinding,
};

pub(crate) struct FileAnalysis {
    pub metric: FileMetric,
    pub functions: Vec<FunctionMetric>,
    pub lint_suppressions: Vec<LintSuppression>,
    pub underscore_bindings: Vec<UnderscoreBinding>,
}

struct FunctionRange {
    name: String,
    line: usize,
    fn_index: usize,
    parameter_open: Option<usize>,
    body_open: usize,
    body_close: usize,
}

pub(crate) fn analyze_source(path: &Path, source: &str) -> FileAnalysis {
    let tokens = tokenize(source);
    let function_ranges = find_functions(&tokens);
    let lint_suppressions = find_lint_suppressions(path, &tokens);
    let underscore_bindings = find_underscore_bindings(path, &tokens, &function_ranges);
    let functions = function_ranges
        .iter()
        .map(|function| FunctionMetric {
            path: path.to_path_buf(),
            name: function.name.clone(),
            line: function.line,
            estimated_complexity: estimate_complexity(&tokens, function, &function_ranges),
        })
        .collect();

    FileAnalysis {
        metric: FileMetric {
            path: path.to_path_buf(),
            bytes: source.len() as u64,
            physical_lines: physical_line_count(source),
        },
        functions,
        lint_suppressions,
        underscore_bindings,
    }
}

fn find_lint_suppressions(path: &Path, tokens: &[Token]) -> Vec<LintSuppression> {
    let mut suppressions = Vec::new();
    let mut index = 0;

    while index < tokens.len() {
        if !is_punctuation(tokens, index, "#") {
            index += 1;
            continue;
        }

        let mut open_bracket = index + 1;
        if is_punctuation(tokens, open_bracket, "!") {
            open_bracket += 1;
        }
        if !is_punctuation(tokens, open_bracket, "[") {
            index += 1;
            continue;
        }
        let Some(close_bracket) = matching_delimiter(tokens, open_bracket, "[", "]") else {
            index += 1;
            continue;
        };

        let mut attribute_index = open_bracket + 1;
        while attribute_index < close_bracket {
            if tokens[attribute_index].kind != TokenKind::Identifier
                || !matches!(tokens[attribute_index].text.as_str(), "allow" | "expect")
                || !is_punctuation(tokens, attribute_index + 1, "(")
            {
                attribute_index += 1;
                continue;
            }

            let Some(close_paren) = matching_delimiter(tokens, attribute_index + 1, "(", ")")
            else {
                attribute_index += 1;
                continue;
            };
            if close_paren > close_bracket {
                attribute_index += 1;
                continue;
            }

            let lint_names = parse_lint_names(tokens, attribute_index + 2, close_paren);
            if !lint_names.is_empty() {
                suppressions.push(LintSuppression {
                    path: path.to_path_buf(),
                    line: Some(tokens[index].line),
                    mechanism: if tokens[attribute_index].text == "allow" {
                        SuppressionMechanism::RustAllowAttribute
                    } else {
                        SuppressionMechanism::RustExpectAttribute
                    },
                    lint_names,
                    detail: format!("Rust {} attribute", tokens[attribute_index].text),
                });
            }
            attribute_index = close_paren + 1;
        }

        index = close_bracket + 1;
    }

    suppressions
}

fn parse_lint_names(tokens: &[Token], start: usize, end: usize) -> Vec<String> {
    let mut lint_names = Vec::new();
    let mut index = start;

    while index < end {
        if tokens[index].kind != TokenKind::Identifier {
            index += 1;
            continue;
        }

        let name_start = index;
        let mut name_end = index + 1;
        while name_end + 1 < end
            && is_punctuation(tokens, name_end, "::")
            && tokens[name_end + 1].kind == TokenKind::Identifier
        {
            name_end += 2;
        }

        if name_end == end || is_punctuation(tokens, name_end, ",") {
            let name = tokens[name_start..name_end]
                .iter()
                .map(|token| token.text.as_str())
                .collect::<String>();
            lint_names.push(name);
            index = name_end;
        } else {
            index += 1;
        }
    }

    lint_names
}

fn find_functions(tokens: &[Token]) -> Vec<FunctionRange> {
    let mut functions = Vec::new();
    for index in 0..tokens.len() {
        let Some(name_token) = tokens.get(index + 1) else {
            continue;
        };
        if tokens[index].kind != TokenKind::Identifier
            || tokens[index].text != "fn"
            || name_token.kind != TokenKind::Identifier
        {
            continue;
        }

        let name = name_token.text.clone();
        let parameter_open = find_parameter_open(tokens, index + 2);
        let Some(body_open) = find_function_body(tokens, index + 2) else {
            continue;
        };
        let Some(body_close) = matching_delimiter(tokens, body_open, "{", "}") else {
            continue;
        };

        functions.push(FunctionRange {
            name,
            line: tokens[index].line,
            fn_index: index,
            parameter_open,
            body_open,
            body_close,
        });
    }
    functions
}

fn estimate_complexity(
    tokens: &[Token],
    function: &FunctionRange,
    functions: &[FunctionRange],
) -> usize {
    let mut complexity = 1usize;
    for index in function.body_open + 1..function.body_close {
        if inside_nested_function(index, function, functions) {
            continue;
        }
        let is_control_flow = tokens[index].kind == TokenKind::Identifier
            && matches!(tokens[index].text.as_str(), "if" | "for" | "while" | "loop");
        let is_branch_operator = is_punctuation(tokens, index, "&&")
            || is_punctuation(tokens, index, "||")
            || is_punctuation(tokens, index, "?");
        if is_control_flow || is_branch_operator {
            complexity += 1;
        }
        if tokens[index].kind != TokenKind::Identifier || tokens[index].text != "match" {
            continue;
        }
        if let Some(open) = find_match_body_open(tokens, index + 1, function.body_close) {
            if let Some(close) = matching_delimiter(tokens, open, "{", "}") {
                complexity += count_match_arms(tokens, open + 1, close).saturating_sub(1);
            }
        }
    }

    complexity
}

fn find_match_body_open(tokens: &[Token], start: usize, end: usize) -> Option<usize> {
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut angle_depth = 0usize;

    for index in start..end {
        if is_punctuation(tokens, index, "(") {
            paren_depth += 1;
        } else if is_punctuation(tokens, index, ")") {
            paren_depth = paren_depth.saturating_sub(1);
        } else if is_punctuation(tokens, index, "[") {
            bracket_depth += 1;
        } else if is_punctuation(tokens, index, "]") {
            bracket_depth = bracket_depth.saturating_sub(1);
        } else if is_punctuation(tokens, index, "<") {
            angle_depth += 1;
        } else if is_punctuation(tokens, index, ">") {
            angle_depth = angle_depth.saturating_sub(1);
        } else if is_punctuation(tokens, index, "{")
            && paren_depth == 0
            && bracket_depth == 0
            && angle_depth == 0
        {
            return Some(index);
        } else if is_punctuation(tokens, index, ";")
            && paren_depth == 0
            && bracket_depth == 0
            && angle_depth == 0
        {
            return None;
        }
    }

    None
}

fn count_match_arms(tokens: &[Token], start: usize, end: usize) -> usize {
    let mut arms = 0usize;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut brace_depth = 0usize;

    for index in start..end {
        if is_punctuation(tokens, index, "(") {
            paren_depth += 1;
        } else if is_punctuation(tokens, index, ")") {
            paren_depth = paren_depth.saturating_sub(1);
        } else if is_punctuation(tokens, index, "[") {
            bracket_depth += 1;
        } else if is_punctuation(tokens, index, "]") {
            bracket_depth = bracket_depth.saturating_sub(1);
        } else if is_punctuation(tokens, index, "{") {
            brace_depth += 1;
        } else if is_punctuation(tokens, index, "}") {
            brace_depth = brace_depth.saturating_sub(1);
        } else if is_punctuation(tokens, index, "=>")
            && paren_depth == 0
            && bracket_depth == 0
            && brace_depth == 0
        {
            arms += 1;
        }
    }

    arms
}

fn find_parameter_open(tokens: &[Token], start: usize) -> Option<usize> {
    let mut angle_depth = 0usize;
    for index in start..tokens.len() {
        if is_punctuation(tokens, index, "<") {
            angle_depth += 1;
        } else if is_punctuation(tokens, index, ">") && angle_depth > 0 {
            angle_depth -= 1;
        } else if is_punctuation(tokens, index, "(") && angle_depth == 0 {
            return Some(index);
        } else if angle_depth == 0
            && (is_punctuation(tokens, index, "{") || is_punctuation(tokens, index, ";"))
        {
            return None;
        }
    }
    None
}

fn find_function_body(tokens: &[Token], start: usize) -> Option<usize> {
    let mut angle_depth = 0usize;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;

    for index in start..tokens.len() {
        if is_punctuation(tokens, index, "<") {
            angle_depth += 1;
        } else if is_punctuation(tokens, index, ">") && angle_depth > 0 {
            angle_depth -= 1;
        } else if is_punctuation(tokens, index, "(") {
            paren_depth += 1;
        } else if is_punctuation(tokens, index, ")") {
            paren_depth = paren_depth.saturating_sub(1);
        } else if is_punctuation(tokens, index, "[") {
            bracket_depth += 1;
        } else if is_punctuation(tokens, index, "]") {
            bracket_depth = bracket_depth.saturating_sub(1);
        } else if angle_depth == 0
            && paren_depth == 0
            && bracket_depth == 0
            && is_punctuation(tokens, index, "{")
        {
            return Some(index);
        } else if angle_depth == 0
            && paren_depth == 0
            && bracket_depth == 0
            && is_punctuation(tokens, index, ";")
        {
            return None;
        }
    }

    None
}

fn find_underscore_bindings(
    path: &Path,
    tokens: &[Token],
    functions: &[FunctionRange],
) -> Vec<UnderscoreBinding> {
    let mut bindings = Vec::new();

    for function in functions {
        if let Some(parameter_open) = function.parameter_open {
            if let Some(parameter_close) = matching_delimiter(tokens, parameter_open, "(", ")") {
                for (start, end) in
                    split_top_level_commas(tokens, parameter_open + 1, parameter_close)
                {
                    if let Some(name_index) = simple_parameter_name(tokens, start, end) {
                        bindings.push(make_binding(path, tokens, function, name_index, true));
                    }
                }
            }
        }

        let mut index = function.body_open + 1;
        while index < function.body_close {
            if inside_nested_function(index, function, functions) {
                index += 1;
                continue;
            }
            if tokens[index].kind == TokenKind::Identifier && tokens[index].text == "let" {
                if let Some(name_index) = simple_let_binding(tokens, index + 1, function.body_close)
                {
                    bindings.push(make_binding(path, tokens, function, name_index, false));
                }
            }
            index += 1;
        }
    }

    bindings
}

fn simple_parameter_name(tokens: &[Token], start: usize, end: usize) -> Option<usize> {
    let mut index = start;
    if is_punctuation(tokens, index, "&") {
        return None;
    }
    if tokens.get(index).is_some_and(|token| token.text == "mut") {
        index += 1;
    }
    is_underscore_identifier(tokens, index)
        .then_some(index)
        .filter(|name_index| *name_index + 1 == end || is_punctuation(tokens, *name_index + 1, ":"))
}

fn simple_let_binding(tokens: &[Token], start: usize, end: usize) -> Option<usize> {
    let mut index = start;
    while index < end && matches!(tokens[index].text.as_str(), "mut" | "ref") {
        index += 1;
    }
    if !is_underscore_identifier(tokens, index) {
        return None;
    }
    let after_name = index + 1;
    if after_name == end
        || is_punctuation(tokens, after_name, ":")
        || is_punctuation(tokens, after_name, "=")
    {
        Some(index)
    } else {
        None
    }
}

fn is_underscore_identifier(tokens: &[Token], index: usize) -> bool {
    tokens.get(index).is_some_and(|token| {
        token.kind == TokenKind::Identifier && token.text.starts_with('_') && token.text != "_"
    })
}

fn make_binding(
    path: &Path,
    tokens: &[Token],
    function: &FunctionRange,
    name_index: usize,
    is_parameter: bool,
) -> UnderscoreBinding {
    let name = tokens[name_index].text.clone();
    let body = &tokens[function.body_open + 1..function.body_close];
    let mut occurrences = body
        .iter()
        .filter(|token| token.kind == TokenKind::Identifier && token.text == name)
        .count();
    if is_parameter {
        occurrences += 1;
    }

    UnderscoreBinding {
        path: path.to_path_buf(),
        function: function.name.clone(),
        name,
        line: tokens[name_index].line,
        occurrences_in_function: occurrences,
    }
}

fn inside_nested_function(
    index: usize,
    function: &FunctionRange,
    functions: &[FunctionRange],
) -> bool {
    functions.iter().any(|nested| {
        nested.fn_index > function.fn_index
            && nested.fn_index < function.body_close
            && index >= nested.fn_index
            && index <= nested.body_close
    })
}

fn split_top_level_commas(tokens: &[Token], start: usize, end: usize) -> Vec<(usize, usize)> {
    let mut segments = Vec::new();
    let mut segment_start = start;
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;
    let mut angle = 0usize;

    for index in start..end {
        if is_punctuation(tokens, index, "(") {
            paren += 1;
        } else if is_punctuation(tokens, index, ")") {
            paren = paren.saturating_sub(1);
        } else if is_punctuation(tokens, index, "[") {
            bracket += 1;
        } else if is_punctuation(tokens, index, "]") {
            bracket = bracket.saturating_sub(1);
        } else if is_punctuation(tokens, index, "{") {
            brace += 1;
        } else if is_punctuation(tokens, index, "}") {
            brace = brace.saturating_sub(1);
        } else if is_punctuation(tokens, index, "<") {
            angle += 1;
        } else if is_punctuation(tokens, index, ">") {
            angle = angle.saturating_sub(1);
        } else if is_punctuation(tokens, index, ",")
            && paren == 0
            && bracket == 0
            && brace == 0
            && angle == 0
        {
            segments.push((segment_start, index));
            segment_start = index + 1;
        }
    }
    if segment_start < end {
        segments.push((segment_start, end));
    }
    segments
}

fn matching_delimiter(tokens: &[Token], open: usize, left: &str, right: &str) -> Option<usize> {
    if !is_punctuation(tokens, open, left) {
        return None;
    }
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(open) {
        if token.kind != TokenKind::Punctuation {
            continue;
        }
        if token.text == left {
            depth += 1;
        } else if token.text == right {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

fn is_punctuation(tokens: &[Token], index: usize, expected: &str) -> bool {
    tokens
        .get(index)
        .is_some_and(|token| token.kind == TokenKind::Punctuation && token.text == expected)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::analyze_source;
    use crate::SuppressionMechanism;

    #[test]
    fn lint_attributes_report_allow_expect_and_cfg_attr() {
        let source = "#![allow(clippy::unwrap_used)]\n\
                      #[expect(dead_code)]\n\
                      #[cfg_attr(test, allow(clippy::pedantic, unused_variables))]\n\
                      fn sample() {}\n";
        let analysis = analyze_source(Path::new("src/lib.rs"), source);

        assert_eq!(analysis.lint_suppressions.len(), 3);
        assert_eq!(
            analysis.lint_suppressions[0].mechanism,
            SuppressionMechanism::RustAllowAttribute
        );
        assert_eq!(
            analysis.lint_suppressions[0].lint_names,
            ["clippy::unwrap_used"]
        );
        assert_eq!(analysis.lint_suppressions[0].line, Some(1));
        assert_eq!(
            analysis.lint_suppressions[1].mechanism,
            SuppressionMechanism::RustExpectAttribute
        );
        assert_eq!(analysis.lint_suppressions[1].lint_names, ["dead_code"]);
        assert_eq!(
            analysis.lint_suppressions[2].lint_names,
            ["clippy::pedantic", "unused_variables"]
        );
        assert_eq!(analysis.lint_suppressions[2].line, Some(3));
    }

    #[test]
    fn underscore_bindings_distinguish_single_and_multiple_occurrences() {
        let source = "fn sample(_quiet: usize, _used: usize) {\n\
                          let _hidden = 1;\n\
                          consume(_used);\n\
                      }\n";
        let analysis = analyze_source(Path::new("src/lib.rs"), source);

        assert_eq!(analysis.underscore_bindings.len(), 3);
        let quiet = analysis
            .underscore_bindings
            .iter()
            .find(|binding| binding.name == "_quiet")
            .unwrap();
        let used = analysis
            .underscore_bindings
            .iter()
            .find(|binding| binding.name == "_used")
            .unwrap();
        let hidden = analysis
            .underscore_bindings
            .iter()
            .find(|binding| binding.name == "_hidden")
            .unwrap();

        assert_eq!(quiet.occurrences_in_function, 1);
        assert_eq!(used.occurrences_in_function, 2);
        assert_eq!(hidden.occurrences_in_function, 1);
        assert_eq!(hidden.line, 2);
    }

    #[test]
    fn complexity_counts_control_flow_logical_operators_question_and_match_arms() {
        let source = "fn complex(value: Option<bool>, left: bool, right: bool) -> Option<()> {\n\
                          if left && right || value.is_some() {}\n\
                          for _index in 0..1 { while false {} }\n\
                          loop { break; }\n\
                          let _value = value?;\n\
                          match value {\n\
                              Some(true) => {},\n\
                              Some(false) => {},\n\
                              None => {},\n\
                          }\n\
                          Some(())\n\
                      }\n";
        let analysis = analyze_source(Path::new("src/lib.rs"), source);

        assert_eq!(analysis.functions.len(), 1);
        assert_eq!(analysis.functions[0].name, "complex");
        assert_eq!(analysis.functions[0].line, 1);
        assert_eq!(analysis.functions[0].estimated_complexity, 10);

        let near_threshold_source = source.replace("loop { break; }\n", "");
        let near_threshold = analyze_source(Path::new("src/lib.rs"), &near_threshold_source);
        assert_eq!(near_threshold.functions[0].estimated_complexity, 9);
    }

    #[test]
    fn complexity_excludes_nested_function_bodies() {
        let source = "fn outer() {\n\
                          fn inner() { if left && right {} match value { Some(_) => {}, None => {} } }\n\
                          if ready {}\n\
                      }\n";
        let analysis = analyze_source(Path::new("src/lib.rs"), source);

        let outer = analysis
            .functions
            .iter()
            .find(|function| function.name == "outer")
            .unwrap();
        let inner = analysis
            .functions
            .iter()
            .find(|function| function.name == "inner")
            .unwrap();

        assert_eq!(outer.estimated_complexity, 2);
        assert_eq!(inner.estimated_complexity, 4);
    }
}
