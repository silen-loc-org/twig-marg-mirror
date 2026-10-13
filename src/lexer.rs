#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Identifier,
    Punctuation,
    Literal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub text: String,
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

pub(crate) fn tokenize(source: &str) -> Vec<Token> {
    Lexer::new(source).run()
}

struct Lexer {
    chars: Vec<char>,
    index: usize,
    line: usize,
    column: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            index: 0,
            line: 1,
            column: 1,
            tokens: Vec::new(),
        }
    }

    fn run(mut self) -> Vec<Token> {
        while self.index < self.chars.len() {
            let current = self.current();
            if current.is_whitespace() {
                self.advance();
            } else if self.starts_with("//") {
                self.skip_line_comment();
            } else if self.starts_with("/*") {
                self.skip_block_comment();
            } else if let Some((prefix_length, hash_count)) = self.raw_string_prefix() {
                self.read_raw_string(prefix_length, hash_count);
            } else if matches!(current, 'b' | 'c') && matches!(self.peek(1), Some('"' | '\'')) {
                self.read_prefixed_quoted_literal();
            } else if current == '"' {
                self.read_quoted_literal('"');
            } else if current == '\'' {
                if self.has_character_literal_end() {
                    self.read_quoted_literal('\'');
                } else {
                    self.push_punctuation("'");
                }
            } else if Self::is_identifier_start(current) {
                self.read_identifier();
            } else if current.is_ascii_digit() {
                self.read_number();
            } else {
                self.read_punctuation();
            }
        }

        self.tokens
    }

    fn current(&self) -> char {
        self.chars[self.index]
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.index + offset).copied()
    }

    fn starts_with(&self, expected: &str) -> bool {
        let expected_length = expected.chars().count();
        self.chars
            .get(self.index..self.index + expected_length)
            .is_some_and(|slice| slice.iter().copied().eq(expected.chars()))
    }

    fn advance(&mut self) -> char {
        let value = self.current();
        self.index += 1;
        if value == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        value
    }

    fn push_token(&mut self, text: String, kind: TokenKind, line: usize, column: usize) {
        self.tokens.push(Token {
            text,
            kind,
            line,
            column,
        });
    }

    fn push_punctuation(&mut self, text: &str) {
        let line = self.line;
        let column = self.column;
        for _ in text.chars() {
            self.advance();
        }
        self.push_token(text.to_owned(), TokenKind::Punctuation, line, column);
    }

    fn skip_line_comment(&mut self) {
        while self.index < self.chars.len() && self.current() != '\n' {
            self.advance();
        }
    }

    fn skip_block_comment(&mut self) {
        self.advance();
        self.advance();
        let mut depth = 1usize;

        while self.index < self.chars.len() && depth > 0 {
            if self.starts_with("/*") {
                self.advance();
                self.advance();
                depth += 1;
            } else if self.starts_with("*/") {
                self.advance();
                self.advance();
                depth -= 1;
            } else {
                self.advance();
            }
        }
    }

    fn raw_string_prefix(&self) -> Option<(usize, usize)> {
        let mut cursor = self.index;
        if matches!(self.chars.get(cursor), Some('b')) {
            cursor += 1;
        }
        if self.chars.get(cursor) != Some(&'r') {
            return None;
        }
        cursor += 1;
        let mut hashes = 0;
        while self.chars.get(cursor) == Some(&'#') {
            hashes += 1;
            cursor += 1;
        }
        if self.chars.get(cursor) == Some(&'"') {
            Some((cursor - self.index + 1, hashes))
        } else {
            None
        }
    }

    fn read_raw_string(&mut self, prefix_length: usize, hash_count: usize) {
        let line = self.line;
        let column = self.column;
        for _ in 0..prefix_length {
            self.advance();
        }

        while self.index < self.chars.len() {
            if self.current() == '"'
                && (0..hash_count).all(|offset| self.peek(offset + 1) == Some('#'))
            {
                self.advance();
                for _ in 0..hash_count {
                    self.advance();
                }
                break;
            }
            self.advance();
        }

        self.push_token("<literal>".to_owned(), TokenKind::Literal, line, column);
    }

    fn read_prefixed_quoted_literal(&mut self) {
        let line = self.line;
        let column = self.column;
        self.advance();
        let quote = self.current();
        self.read_quoted_contents(quote);
        self.push_token("<literal>".to_owned(), TokenKind::Literal, line, column);
    }

    fn read_quoted_literal(&mut self, quote: char) {
        let line = self.line;
        let column = self.column;
        self.read_quoted_contents(quote);
        self.push_token("<literal>".to_owned(), TokenKind::Literal, line, column);
    }

    fn read_quoted_contents(&mut self, quote: char) {
        self.advance();
        while self.index < self.chars.len() {
            match self.advance() {
                '\\' if self.index < self.chars.len() => {
                    self.advance();
                }
                value if value == quote => break,
                _ => {}
            }
        }
    }

    fn has_character_literal_end(&self) -> bool {
        let first = self.chars.get(self.index + 1).copied();
        match first {
            Some('\\') => {
                let escaped = self.index + 2;
                match self.chars.get(escaped).copied() {
                    Some('u') if self.chars.get(escaped + 1) == Some(&'{') => {
                        let mut cursor = escaped + 2;
                        while cursor < self.chars.len() && self.chars[cursor] != '}' {
                            cursor += 1;
                        }
                        self.chars.get(cursor + 1) == Some(&'\'')
                    }
                    Some('x') => self.chars.get(escaped + 3) == Some(&'\''),
                    Some(_) => self.chars.get(escaped + 1) == Some(&'\''),
                    None => false,
                }
            }
            Some(value) if value != '\n' && value != '\r' => {
                self.chars.get(self.index + 2) == Some(&'\'')
            }
            _ => false,
        }
    }

    fn read_identifier(&mut self) {
        let line = self.line;
        let column = self.column;
        let raw_identifier = self.current() == 'r'
            && self.peek(1) == Some('#')
            && self.peek(2).is_some_and(Self::is_identifier_start);
        let mut identifier = String::new();
        if raw_identifier {
            identifier.push(self.advance());
            identifier.push(self.advance());
        }
        identifier.push(self.advance());
        while self.index < self.chars.len() && Self::is_identifier_continue(self.current()) {
            identifier.push(self.advance());
        }
        self.push_token(identifier, TokenKind::Identifier, line, column);
    }

    fn read_number(&mut self) {
        let line = self.line;
        let column = self.column;
        while self.index < self.chars.len()
            && (self.current().is_alphanumeric() || self.current() == '_')
        {
            self.advance();
        }
        self.push_token("<literal>".to_owned(), TokenKind::Literal, line, column);
    }

    fn read_punctuation(&mut self) {
        let pair = match (self.current(), self.peek(1)) {
            (':', Some(':')) => Some("::"),
            ('=', Some('>')) => Some("=>"),
            ('&', Some('&')) => Some("&&"),
            ('|', Some('|')) => Some("||"),
            ('-', Some('>')) => Some("->"),
            _ => None,
        };
        if let Some(pair) = pair {
            self.push_punctuation(pair);
        } else {
            let value = self.current().to_string();
            self.push_punctuation(&value);
        }
    }

    fn is_identifier_start(value: char) -> bool {
        value == '_' || value.is_alphabetic()
    }

    fn is_identifier_continue(value: char) -> bool {
        value == '_' || value.is_alphanumeric()
    }
}

#[cfg(test)]
mod tests {
    use super::{tokenize, TokenKind};

    #[test]
    fn tokenizer_ignores_comments_and_string_contents() {
        let source = r####"
            // #[allow(clippy::unwrap_used)]
            /* outer /* nested #[expect(dead_code)] */ comment */
            let message = "fn fake() { if true { _hidden } }";
            let raw = r###"#[allow(unused)] fn fake() {}"###;
            let character = '#';
        "####;

        let tokens = tokenize(source);
        let identifiers: Vec<_> = tokens
            .iter()
            .filter(|token| token.kind == TokenKind::Identifier)
            .map(|token| token.text.as_str())
            .collect();

        assert_eq!(
            identifiers,
            ["let", "message", "let", "raw", "let", "character"]
        );
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Literal)
                .count(),
            3
        );
    }

    #[test]
    fn tokenizer_keeps_lifetimes_and_combines_analysis_operators() {
        let tokens = tokenize("fn borrow<'a>(_arg: &'a str) { if true && false || ok {} }");
        let spellings: Vec<_> = tokens.iter().map(|token| token.text.as_str()).collect();

        assert!(spellings.contains(&"'"));
        assert!(spellings.contains(&"&&"));
        assert!(spellings.contains(&"||"));
        assert!(spellings.contains(&"_arg"));
    }

    #[test]
    fn tokenizer_handles_byte_raw_strings_escaped_chars_and_unicode_identifiers() {
        let source = r####"let bytes = br##"fn fake() {}"##;
let quote = '\u{27}';
fn café() {}"####;
        let tokens = tokenize(source);
        let identifiers: Vec<_> = tokens
            .iter()
            .filter(|token| token.kind == TokenKind::Identifier)
            .map(|token| token.text.as_str())
            .collect();

        assert_eq!(identifiers, ["let", "bytes", "let", "quote", "fn", "café"]);
        let function = tokens
            .iter()
            .find(|token| token.kind == TokenKind::Identifier && token.text == "fn")
            .unwrap();
        assert_eq!(function.line, 3);
    }
}
