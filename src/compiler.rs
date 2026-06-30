use crate::{
    chunk::Chunk,
    scanner::{Scanner, Token, TokenType},
};

pub struct Compiler<'c> {
    scanner: Scanner<'c>,
    parser: Parser<'c>,
}

pub struct Parser<'p> {
    current: Option<Token<'p>>,
    previous: Option<Token<'p>>,
    had_error: bool,
    panic_mode: bool,
}

impl<'c> Compiler<'c> {
    pub fn new(source: &'c str) -> Self {
        Compiler {
            scanner: Scanner::new(source),
            parser: Parser {
                current: None,
                previous: None,
                had_error: false,
                panic_mode: false,
            },
        }
    }
    pub fn compile(&mut self) -> Result<Chunk, ()> {
        self.advance();
        self.expression();
        self.consume(TokenType::Eof, "Expect end of expression.");

        // clox returns true if everything went well, false if there was an
        // error, and the chunk is returned via an out parameter. I feel like
        // returning a result is more idiomatic in Rust, so we do that instead.
        if self.parser.had_error {
            Err(())
        } else {
            Ok(Chunk::new())
        }
    }

    fn advance(&mut self) {
        // Stash the current token in previous.
        self.parser.previous = self.parser.current.take();
        loop {
            // Step forward through token stream, store the next token in
            // current.
            self.parser.current = Some(self.scanner.scan_token());
            let token = self.parser.current.as_ref().unwrap();
            if token.token_type != TokenType::Error {
                break;
            }
            // Report the error and continue scanning until we hit a non-error
            // or reach the end.
            self.error(&token.lexeme);
        }
    }
    /// Advance but also validate that the token has an expected type,
    /// otherwise, report an error.
    fn consume(&mut self, token_type: TokenType, message: &str) {
        if self.parser.current.as_ref().unwrap().token_type == token_type {
            self.advance();
            return;
        }

        self.error_at_current(message);
    }

    /// Report an error at the location of the current token.
    fn error_at_current(&mut self, message: &str) {
        // Pull the location out of the current token and forward to error_at.
        // TODO: I'd prefer if we didn't clone here, but just borrowed the
        // token, in the end, we're just _reading_ from the token, not mutating
        // it. The issue is that by borrowing the token, we're borrowing self,
        // and then we need to borrow self again (mutably this time) to call
        // error_at, which needs to write to self.parser.had_error.
        // This makes one & and one &mut, which is not allowed.
        // So for now, we just clone the token. This is simpler and works. A
        // possible solution would be to use Cell<boolean> for had_error.
        let token = self.parser.current.clone().unwrap();
        self.error_at(&token, message);
    }
    /// Report an error at the location of the token we just consumed (previous).
    fn error(&mut self, message: &str) {
        // Pull the location out of the previous token and forward to error_at.
        // See comment in error_at_current for why we clone here.
        let token = self.parser.previous.clone().unwrap();
        self.error_at(&token, message);
    }
    fn error_at(&mut self, token: &Token, message: &str) {
        if self.parser.panic_mode {
            return;
        }
        self.parser.panic_mode = true;

        eprint!("[line {}] Error at", token.line);
        match token.token_type {
            TokenType::Eof => eprint!(" at end"),
            _ => eprint!(" '{}'", token.lexeme),
        }
        eprintln!(": {}", message);
        self.parser.had_error = true;
    }
}
