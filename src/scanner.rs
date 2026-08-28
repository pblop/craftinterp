pub struct Scanner<'s> {
    source: &'s str,
    token_start: usize,
    current: usize,
    line: usize,
}

crate::enum_str! {
    #[derive(Debug, PartialEq, Clone)]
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
        For,
        Fun,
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

        Error,
        Eof,
        Placeholder,
    }
}
impl TokenType {
    pub const COUNT: usize = TokenType::Placeholder as usize + 1;
}

#[derive(Debug, Clone)]
pub struct Token<'t> {
    pub token_type: TokenType,
    pub lexeme: &'t str,
    pub line: usize,
}
impl<'t> Token<'t> {
    pub fn placeholder() -> Self {
        Token {
            token_type: TokenType::Placeholder,
            lexeme: "",
            line: 0,
        }
    }

    pub fn identifiers_equal(&self, other: &Self) -> bool{
        self.lexeme == other.lexeme
    }
    pub fn identifiers_equal_str(&self, other: &str) -> bool{
        self.lexeme == other
    }
}

macro_rules! two_char_token {
    ($self:expr, $chareq:expr, $token1:expr, $token2:expr) => {{
        let matched = $self.r#match($chareq);
        $self.make_token(if matched { $token2 } else { $token1 })
    }};
}

impl<'s> Scanner<'s> {
    pub fn new(source: &'s str) -> Self {
        Scanner {
            source: source,
            token_start: 0,
            current: 0,
            line: 1,
        }
    }
    pub fn scan_token(&mut self) -> Token<'s> {
        self.skip_whitespace();
        self.token_start = self.current;

        if self.is_at_end() {
            return self.make_token(TokenType::Eof);
        }

        let c = self.advance();
        match c {
            '(' => self.make_token(TokenType::LeftParen),
            ')' => self.make_token(TokenType::RightParen),
            '{' => self.make_token(TokenType::LeftBrace),
            '}' => self.make_token(TokenType::RightBrace),
            ';' => self.make_token(TokenType::Semicolon),
            ',' => self.make_token(TokenType::Comma),
            '.' => self.make_token(TokenType::Dot),
            '-' => self.make_token(TokenType::Minus),
            '+' => self.make_token(TokenType::Plus),
            '/' => self.make_token(TokenType::Slash),
            '*' => self.make_token(TokenType::Star),
            '!' => two_char_token!(self, '=', TokenType::Bang, TokenType::BangEqual),
            '=' => two_char_token!(self, '=', TokenType::Equal, TokenType::EqualEqual),
            '<' => two_char_token!(self, '=', TokenType::Less, TokenType::LessEqual),
            '>' => two_char_token!(self, '=', TokenType::Greater, TokenType::GreaterEqual),
            '"' => self.string(),
            c if c.is_digit(10) => self.number(),
            c if Self::is_valid_identifier_char(c, true) => self.identifier(),
            _ => self.error_token("Unexpected character."),
        }
    }
    fn advance(&mut self) -> char {
        let c = self.source.chars().nth(self.current).unwrap();
        self.current += 1;
        c
    }
    fn r#match(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }
        let c = self.source.chars().nth(self.current).unwrap();
        if c == expected {
            // only advance if matched
            self.current += 1;
            true
        } else {
            false
        }
    }
    fn peek(&self) -> u8 {
        // TODO: this is NOT UTF-8 compliant
        self.source.as_bytes()[self.current]
    }
    fn peek_next(&self) -> u8 {
        self.source.as_bytes()[self.current + 1]
    }
    fn skip_whitespace(&mut self) {
        loop {
            let c = self.peek();
            match c {
                b' ' | b'\r' | b'\t' => {
                    self.advance();
                }
                b'\n' => {
                    self.line += 1;
                    self.advance();
                }
                b'/' => {
                    if self.peek_next() == b'/' {
                        // A comment goes until the end of the line.
                        while let ch = self.peek()
                            && ch != b'\n'
                        {
                            self.advance();
                        }
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
    }
    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }
    fn string(&mut self) -> Token<'s> {
        while let c = self.peek()
            && c != b'"'
        {
            if c == b'\n' {
                self.line += 1;
            }
            self.advance();
        }

        if self.is_at_end() {
            return self.error_token("Unterminated string.");
        }

        // The closing ".
        self.advance();
        self.make_token(TokenType::String)
    }
    fn number(&mut self) -> Token<'s> {
        while let c = self.peek()
            && c.is_ascii_digit()
        {
            self.advance();
        }

        // Look for a fractional part.
        if self.peek() == b'.' && self.peek_next().is_ascii_digit() {
            // Consume the "."
            self.advance();

            while let c = self.peek()
                && c.is_ascii_digit()
            {
                self.advance();
            }
        }
        self.make_token(TokenType::Number)
    }
    fn identifier(&mut self) -> Token<'s> {
        while let c = self.peek()
            // NOTE: I think this "as char" is very unsafe
            && Self::is_valid_identifier_char(c as char, false)
        {
            self.advance();
        }
        let ident = &self.source[self.token_start..self.current];
        self.make_token(Self::identifier_token_type(ident))
    }
    fn make_token(&self, token_type: TokenType) -> Token<'s> {
        Token {
            token_type,
            lexeme: &self.source[self.token_start..self.current],
            line: self.line as usize,
        }
    }
    fn error_token(&self, message: &'s str) -> Token<'s> {
        Token {
            token_type: TokenType::Error,
            lexeme: message,
            line: self.line as usize,
        }
    }

    // static methods
    fn is_valid_identifier_char(c: char, first_character: bool) -> bool {
        if first_character {
            c.is_alphabetic() || c == '_'
        } else {
            c.is_alphanumeric() || c == '_'
        }
    }
    fn identifier_token_type(ident: &str) -> TokenType {
        // This is probably slow. I think rust just performs regular string
        // comparisons here.
        match ident {
            "and" => TokenType::And,
            "class" => TokenType::Class,
            "else" => TokenType::Else,
            "false" => TokenType::False,
            "for" => TokenType::For,
            "fun" => TokenType::Fun,
            "if" => TokenType::If,
            "nil" => TokenType::Nil,
            "or" => TokenType::Or,
            "print" => TokenType::Print,
            "return" => TokenType::Return,
            "super" => TokenType::Super,
            "this" => TokenType::This,
            "true" => TokenType::True,
            "var" => TokenType::Var,
            "while" => TokenType::While,
            _ => TokenType::Identifier,
        }
    }
}
