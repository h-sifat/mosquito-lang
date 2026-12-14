use crate::tokens::{Spanned, TokenType};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub enum LexError {
    UnterminatedChar {
        line: usize,
        start_idx: usize,
    },
    InvalidChar {
        line: usize,
        start_idx: usize,
        message: String,
    },
    UnterminatedString {
        line: usize,
        start_idx: usize,
    },
    InvalidString {
        line: usize,
        start_idx: usize,
        message: String,
    },
    UnknownOperator {
        line: usize,
        start_idx: usize,
        operator: char,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum ParseStrLikeResult {
    Ok(Vec<char>),
    Unterminated,
    InvalidEscape(char),
}

impl std::fmt::Display for LexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LexError::UnterminatedChar { line, .. } => {
                write!(f, "line {line}: unterminated character literal")
            }
            LexError::InvalidChar { line, message, .. } => {
                write!(f, "line {line}: {message}")
            }
            LexError::UnterminatedString { line, .. } => {
                write!(f, "line {line}: unterminated string literal")
            }
            LexError::InvalidString { line, message, .. } => {
                write!(f, "line {line}: {message}")
            }
            LexError::UnknownOperator { line, operator, .. } => {
                write!(f, "line {line}: Invalid operator: '{operator}'")
            }
        }
    }
}

impl std::error::Error for LexError {}

#[derive(Debug)]
pub struct Lexer {
    source: Vec<char>,
    cursor_idx: usize,
    column_idx: usize,
    pub line_num: usize,
    max_operator_len: usize,
    operator_starting_chars: HashSet<char>,
    operator_map: HashMap<String, TokenType>,
}

impl Lexer {
    pub fn new(source: &str) -> Lexer {
        use TokenType::*;

        let entries = vec![
            ("=", Assignment),
            ("==", Equality),
            ("=>", FatArrow),
            ("!", LogicalNot),
            ("&&", LogicalAnd),
            ("||", LogicalOr),
            ("&&=", LogicalAndEqual),
            ("||=", LogicalOrEqual),
            ("!=", Inequality),
            ("+", Plus),
            ("+=", PlusEqual),
            ("-", Minus),
            ("-=", MinusEqual),
            ("<", LessThan),
            ("<=", LessThanOrEqual),
            (">", GreaterThan),
            (">=", GreaterThanOrEqual),
            (":", Colon),
            ("::", DoubleColon),
            ("*", Multiplication),
            ("*=", MultiplicationEqual),
            ("/", Division),
            ("/=", DivisionEqual),
            ("%", Modulus),
            ("%=", ModulusEqual),
        ];

        let operator_starting_chars: HashSet<char> = entries
            .iter()
            .map(|(k, _v)| k.chars().next().unwrap())
            .collect();

        let max_operator_len = entries.iter().map(|(k, _v)| k.len()).max().unwrap();

        Lexer {
            line_num: 1,
            cursor_idx: 0,
            column_idx: 0,
            max_operator_len,
            operator_starting_chars,
            source: source.chars().collect(),
            operator_map: HashMap::from_iter(entries.into_iter().map(|(k, v)| (k.to_owned(), v))),
        }
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.cursor_idx).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.source.get(self.cursor_idx + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;

        if c == '\n' {
            self.line_num += 1;
            self.column_idx = 0;
        } else {
            self.column_idx += 1;
        }

        self.cursor_idx += 1;

        Some(c)
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\t') | Some('\r') | Some('\n') => {
                    self.advance();
                }
                Some('/') if self.peek_next() == Some('/') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.advance();
                    }
                }
                _ => break,
            }
        }
    }

    fn eat_digits(&mut self, lexeme: &mut String) {
        while let Some(c) = self.peek() {
            if !c.is_ascii_digit() {
                break;
            }

            lexeme.push(c);
            self.advance();
        }
    }

    fn get_escaped_char(c: char) -> Option<char> {
        match c {
            'n' => Some('\n'),
            't' => Some('\t'),
            _ => None,
        }
    }

    fn parse_str_like(&mut self, delimiter: char) -> ParseStrLikeResult {
        if self.advance() != Some(delimiter) {
            panic!("Not start of string literal");
        }

        let mut has_escape = false;
        let mut has_reached_end = false;
        let mut res: Vec<char> = vec![];

        while let Some(c) = self.peek() {
            match c {
                _ if c == '\\' || c == delimiter => {
                    if has_escape {
                        res.push(c);
                        has_escape = false;
                    } else {
                        if c == '\\' {
                            has_escape = true
                        } else {
                            // end of literal
                            self.advance();
                            has_reached_end = true;
                            break;
                        }
                    }
                }

                '\n' => return ParseStrLikeResult::Unterminated,

                _ => {
                    if has_escape {
                        if let Some(escaped) = Self::get_escaped_char(c) {
                            res.push(escaped);
                        } else {
                            return ParseStrLikeResult::InvalidEscape(c);
                        }

                        has_escape = false;
                    } else {
                        res.push(c);
                    }
                }
            }

            self.advance();
        }

        if !has_reached_end {
            return ParseStrLikeResult::Unterminated;
        }

        ParseStrLikeResult::Ok(res)
    }

    /// Before calling this function make sure that the current char is: "
    fn scan_str_literal(&mut self) -> Result<TokenType, LexError> {
        let start_idx = self.column_idx;

        match self.parse_str_like('"') {
            ParseStrLikeResult::Ok(res) => Ok(TokenType::StringVal(String::from_iter(res))),
            ParseStrLikeResult::Unterminated => Err(LexError::UnterminatedString {
                start_idx,
                line: self.line_num,
            }),

            ParseStrLikeResult::InvalidEscape(c) => Err(LexError::InvalidString {
                start_idx,
                line: self.line_num,
                message: format!("Invalid escape sequence '\\{c}'"),
            }),
        }
    }

    /// Before calling this function make sure that the current char is: '
    fn scan_char_literal(&mut self) -> Result<TokenType, LexError> {
        let start_idx = self.column_idx;

        match self.parse_str_like('\'') {
            ParseStrLikeResult::Ok(res) => {
                if res.len() != 1 {
                    return Err(LexError::InvalidChar {
                        start_idx,
                        line: self.line_num,
                        message: format!(
                            "Character literal must contain exactly one character, found {}",
                            res.len()
                        ),
                    });
                }

                return Ok(TokenType::Char(res[0]));
            }
            ParseStrLikeResult::Unterminated => Err(LexError::UnterminatedChar {
                start_idx,
                line: self.line_num,
            }),

            ParseStrLikeResult::InvalidEscape(c) => Err(LexError::InvalidChar {
                start_idx,
                line: self.line_num,
                message: format!("Invalid escape sequence '\\{c}'"),
            }),
        }
    }

    fn scan_number(&mut self) -> f64 {
        let mut lexeme = String::new();

        self.eat_digits(&mut lexeme);

        // only treat '.' as a decimal point if a digit follows it —
        // otherwise it's member-access Dot and we leave it untouched
        let has_fraction =
            self.peek() == Some('.') && self.peek_next().is_some_and(|c| c.is_ascii_digit());

        if has_fraction {
            lexeme.push('.');
            self.advance();

            self.eat_digits(&mut lexeme);
        }

        lexeme
            .parse::<f64>()
            .unwrap_or_else(|_| panic!("scan_number produced an unparsable lexeme: '{lexeme}'"))
    }

    fn is_start_of_identifier(&self, c: char) -> bool {
        return c.is_ascii_alphabetic() || c == '_';
    }

    /// make sure that the self.is_start_of_identifier(current_char) == true
    fn scan_identifier(&mut self) -> String {
        let mut ident = String::new();

        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' {
                ident.push(c);
                self.advance();
            } else {
                break;
            }
        }

        ident
    }

    /// @WARN: Before calling this method make sure that the current char belongs
    /// to the self.operator_starting_chars set
    fn scan_operators(&mut self) -> Result<TokenType, LexError> {
        let max_available_len = (self.source.len() - self.cursor_idx).min(self.max_operator_len);

        for i in 0..max_available_len {
            let end_idx = self.cursor_idx + max_available_len - i - 1;

            let op_str = &self.source[self.cursor_idx..=(end_idx)]
                .iter()
                .collect::<String>();

            if let Some(token) = self.operator_map.get(op_str).cloned() {
                for _ in 0..op_str.len() {
                    self.advance();
                }

                return Ok(token);
            }
        }

        Err(LexError::UnknownOperator {
            operator: self.peek().unwrap(),
            line: self.line_num,
            start_idx: self.column_idx,
        })
    }

    pub fn tokenize(&mut self) -> Result<Vec<Spanned>, LexError> {
        let mut tokens = vec![];

        loop {
            self.skip_trivia();
            let line = self.line_num;

            let Some(c) = self.peek() else {
                tokens.push(Spanned {
                    token: TokenType::Eof,
                    line,
                });
                break;
            };

            let token = (|| {
                // numbers
                if c.is_ascii_digit() {
                    return Ok(TokenType::Number(self.scan_number()));
                }

                // punctuations
                if let Some(token) = TokenType::to_punctuation_token(&c) {
                    self.advance();
                    return Ok(token);
                }

                // keywords, booleans or identifiers
                if self.is_start_of_identifier(c) {
                    let ident = self.scan_identifier();
                    return Ok(TokenType::to_keyword_or_bool_data_value(&ident)
                        .unwrap_or(TokenType::Ident(ident)));
                }

                // chars
                if c == '\'' {
                    return self.scan_char_literal();
                }

                // strings
                if c == '"' {
                    return self.scan_str_literal();
                }

                // operators
                if self.operator_starting_chars.contains(&c) {
                    return self.scan_operators();
                }

                return Err(LexError::UnknownOperator {
                    operator: c,
                    line: self.line_num,
                    start_idx: self.column_idx,
                });
            })()?;

            tokens.push(Spanned { token, line });
        }

        Ok(tokens)
    }
}

#[cfg(test)]
mod tests;
