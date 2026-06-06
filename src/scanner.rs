use std::{collections::HashMap, fmt::Display, sync::LazyLock};

use crate::Lox;

static KEYWORDS: LazyLock<HashMap<String, TokenType>> = LazyLock::new(|| {
    HashMap::from_iter(
        [
            ("and", TokenType::And),
            ("class", TokenType::Class),
            ("else", TokenType::Else),
            ("false", TokenType::False),
            ("for", TokenType::For),
            ("fun", TokenType::Fun),
            ("if", TokenType::If),
            ("nil", TokenType::Nil),
            ("or", TokenType::Or),
            ("print", TokenType::Print),
            ("return", TokenType::Return),
            ("super", TokenType::Super),
            ("this", TokenType::This),
            ("true", TokenType::True),
            ("var", TokenType::Var),
            ("while", TokenType::While),
        ]
        .map(|(s, t)| (s.into(), t)),
    )
});

pub struct Scanner<'a> {
    source: String,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: usize,
    lox: &'a mut Lox,
}

impl<'scanner, 'lox: 'scanner> Scanner<'scanner> {
    pub fn new(source: &'lox str, lox: &'lox mut Lox) -> Self {
        Self {
            source: source.to_string(),
            tokens: vec![],
            start: 0,
            current: 0,
            line: 1,
            lox,
        }
    }

    pub fn scan_tokens(&mut self) -> Vec<Token> {
        while !self.is_at_end() {
            self.start = self.current;
            match Self::scan_token(self) {
                TokenScanOp::Token(token_type) => {
                    let text = &self.source[self.start..self.current];

                    match token_type {
                        TokenType::String => {
                            let value = &self.source[self.start + 1..self.current - 1];
                            self.tokens.push(Token::new(
                                token_type,
                                text.to_owned(),
                                Some(Literal::String(value.to_string())),
                                self.line,
                            ));
                        }
                        TokenType::Number => {
                            let value = &self.source[self.start..self.current]
                                .parse::<f64>()
                                .unwrap();
                            self.tokens.push(Token::new(
                                token_type,
                                text.to_owned(),
                                Some(Literal::Number(*value)),
                                self.line,
                            ));
                        }
                        TokenType::Identifier => {
                            // if doesn't match a reserved keyword, must be user-defined keyword
                            let keyword_type = KEYWORDS.get(text).unwrap_or(&TokenType::Identifier);

                            self.tokens.push(Token::new(
                                *keyword_type,
                                text.to_owned(),
                                None,
                                self.line,
                            ));
                        }
                        _ => {
                            self.tokens.push(Token::new(
                                token_type,
                                text.to_owned(),
                                Some(Literal::String(text.to_string())),
                                self.line,
                            ));
                        }
                    };
                }
                TokenScanOp::Error(err_msg) => {
                    self.lox.error(self.line, err_msg);
                    break;
                }
                _ => {}
            }
        }

        self.tokens
            .push(Token::new(TokenType::Eof, String::new(), None, self.line));

        self.tokens.to_owned()
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn scan_token(scanner: &mut Scanner) -> TokenScanOp {
        match Self::advance(scanner) {
            '(' => TokenScanOp::Token(TokenType::LeftParen),
            ')' => TokenScanOp::Token(TokenType::RightParen),
            '{' => TokenScanOp::Token(TokenType::LeftBrace),
            '}' => TokenScanOp::Token(TokenType::RightBrace),
            ',' => TokenScanOp::Token(TokenType::Comma),
            '.' => TokenScanOp::Token(TokenType::Dot),
            '-' => TokenScanOp::Token(TokenType::Minus),
            '+' => TokenScanOp::Token(TokenType::Plus),
            ';' => TokenScanOp::Token(TokenType::Semicolon),
            '*' => TokenScanOp::Token(TokenType::Star),
            '!' => {
                if Self::match_next(scanner, '=') {
                    TokenScanOp::Token(TokenType::BangEqual)
                } else {
                    TokenScanOp::Token(TokenType::Bang)
                }
            }
            '=' => {
                if Self::match_next(scanner, '=') {
                    TokenScanOp::Token(TokenType::EqualEqual)
                } else {
                    TokenScanOp::Token(TokenType::Equal)
                }
            }
            '<' => {
                if Self::match_next(scanner, '=') {
                    TokenScanOp::Token(TokenType::LessEqual)
                } else {
                    TokenScanOp::Token(TokenType::Less)
                }
            }
            '>' => {
                if Self::match_next(scanner, '=') {
                    TokenScanOp::Token(TokenType::GreaterEqual)
                } else {
                    TokenScanOp::Token(TokenType::Greater)
                }
            }
            '/' => {
                if Self::match_next(scanner, '/') {
                    while Self::peek(scanner) != '\n' && !scanner.is_at_end() {
                        Self::advance(scanner);
                    }
                    TokenScanOp::Noop
                } else {
                    TokenScanOp::Token(TokenType::Slash)
                }
            }
            ' ' | '\r' | '\t' => TokenScanOp::Noop,
            '\n' => {
                scanner.line = scanner.line.saturating_add(1);
                TokenScanOp::Noop
            }
            '"' => {
                if Self::string(scanner) {
                    TokenScanOp::Token(TokenType::String)
                } else {
                    TokenScanOp::Error("Unterminated string.".to_string())
                }
            }
            'o' if Self::match_next(scanner, 'r') => TokenScanOp::Token(TokenType::Or),
            d if d.is_ascii_digit() => {
                Self::number(scanner);
                TokenScanOp::Token(TokenType::Number)
            }
            c @ '_' | c if c.is_ascii_alphabetic() => {
                Self::identifier(scanner);
                TokenScanOp::Token(TokenType::Identifier)
            }
            _ => TokenScanOp::Error("Unexpected character.".to_string()),
        }
    }

    fn identifier(scanner: &mut Scanner) {
        while Self::peek(scanner).is_ascii_alphanumeric() {
            Self::advance(scanner);
        }
    }

    fn number(scanner: &mut Scanner) {
        while Self::peek(scanner).is_ascii_digit() {
            Self::advance(scanner);
        }

        if Self::peek(scanner) == '.' && Self::peek_next(scanner).is_ascii_digit() {
            Self::advance(scanner);

            while Self::peek(scanner).is_ascii_digit() {
                Self::advance(scanner);
            }
        }
    }

    fn string(scanner: &mut Scanner) -> bool {
        while Self::peek(scanner) != '"' && !scanner.is_at_end() {
            if Self::peek(scanner) == '\n' {
                scanner.line = scanner.line.saturating_add(1);
            }
            Self::advance(scanner);
        }

        if scanner.is_at_end() {
            return false;
        }

        Self::advance(scanner);

        true
    }

    fn advance(scanner: &mut Scanner) -> char {
        let c = scanner.source[scanner.current..=scanner.current]
            .chars()
            .next()
            .unwrap();

        scanner.current = scanner.current.saturating_add(1);

        c
    }

    fn match_next(scanner: &mut Scanner, expected: char) -> bool {
        if scanner.is_at_end()
            || scanner.source[scanner.current..=scanner.current] != format!("{expected}")
        {
            return false;
        }

        scanner.current = scanner.current.saturating_add(1);
        true
    }

    fn peek(scanner: &mut Scanner) -> char {
        if scanner.is_at_end() {
            '\0'
        } else {
            scanner.source[scanner.current..=scanner.current]
                .chars()
                .next()
                .unwrap()
        }
    }

    fn peek_next(scanner: &mut Scanner) -> char {
        if let Some(next) = scanner.current.checked_add(1) {
            if next >= scanner.source.len() {
                '\0'
            } else {
                scanner.source[next..=next].chars().next().unwrap()
            }
        } else {
            '\0'
        }
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    token_type: TokenType,
    lexeme: String,
    literal: Option<Literal>,
    line: usize,
}

impl Token {
    pub fn new(
        token_type: TokenType,
        lexeme: String,
        literal: Option<Literal>,
        line: usize,
    ) -> Self {
        Self {
            token_type,
            lexeme,
            literal: None,
            line,
        }
    }
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} {} literal", self.token_type, self.lexeme)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TokenType {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two character tokens.
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals.
    Identifier,
    String,
    Number,

    // Keywords.
    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    Eof,
}

#[derive(Debug, Clone)]
enum Literal {
    String(String),
    Number(f64),
}

enum TokenScanOp {
    Token(TokenType),
    Noop,
    Error(String),
}
