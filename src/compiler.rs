use crate::{
    chunk::{Chunk, OpCode},
    scanner::{Scanner, Token, TokenType},
    value::Value,
};

pub struct Compiler<'c> {
    scanner: Scanner<'c>,
    parser: Parser<'c>,
    compiling_chunk: Option<Chunk>,
}

pub struct Parser<'p> {
    current: Token<'p>,
    previous: Token<'p>,
    had_error: bool,
    panic_mode: bool,
}

pub enum Precedence {
    None,
    Assignment, // =
    Or,         // or
    And,        // and
    Equality,   // == !=
    Comparison, // < > <= >=
    Term,       // + -
    Factor,     // * /
    Unary,      // ! -
    Call,       // . ()
    Primary,
}

impl<'c> Compiler<'c> {
    pub fn new(source: &'c str) -> Self {
        Compiler {
            scanner: Scanner::new(source),
            parser: Parser {
                current: Token::placeholder(),
                previous: Token::placeholder(),
                had_error: false,
                panic_mode: false,
            },
            compiling_chunk: None,
        }
    }
    pub fn compile(&mut self) -> Result<Chunk, ()> {
        self.compiling_chunk = Some(Chunk::new());
        self.advance();
        self.expression();
        self.consume(TokenType::Eof, "Expect end of expression.");
        self.end_compiler();

        // clox returns true if everything went well, false if there was an
        // error, and the chunk is returned via an out parameter. I feel like
        // returning a result is more idiomatic in Rust, so we do that instead.
        if self.parser.had_error {
            Err(())
        } else {
            Ok(self
                .compiling_chunk
                .expect("Expected created chunk to exist"))
        }
    }

    fn advance(&mut self) {
        // Stash the current token in previous. Replace current with placeholder
        // to prevent current from ever having unformed tokens.
        self.parser.previous = std::mem::replace(&mut self.parser.current, Token::placeholder());
        loop {
            // Step forward through token stream, store the next token in
            // current.
            self.parser.current = self.scanner.scan_token();
            let token = &self.parser.current;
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

    fn emit_byte(&mut self, byte: u8) {
        match &mut self.compiling_chunk {
            Some(chunk) => {
                let previous_line = self.parser.previous.as_ref().unwrap().line;
                chunk.write(byte, previous_line);
            }
            None => todo!(),
        }
    }
    fn emit_bytes(&mut self, byte1: u8, byte2: u8) {
        self.emit_byte(byte1);
        self.emit_byte(byte2);
    }
    fn emit_return(&mut self) {
        self.emit_byte(OpCode::Return.into());
    }
    fn emit_constant(&mut self, value: Value) {
        let constant = self.make_constant(value);
        self.emit_bytes(OpCode::Constant.into(), constant);
    }
    fn make_constant(&mut self, value: Value) -> u8 {
        let constant = self.compiling_chunk.as_mut().unwrap().add_constant(value);
        if constant > u8::MAX {
            self.error("Too many constants in one chunk");
            0
        } else {
            constant
        }
    }
    fn end_compiler(&mut self) {
        self.emit_return();
    }

    /// Handle expressions grouped within parentheses: `(expression)`
    fn grouping(&mut self) {
        // Assume the initial ( has already been consumed.
        // Call back into expression() to compile the expression between the
        // parentheses.
        self.expression();
        // Then parse the closing ).
        self.consume(TokenType::RightParen, "Expect ')' after expression.");
    }
    fn number(&mut self) {
        // Assume the token for the number literal has been consumed and is
        // stored in previous.
        let string = self.parser.previous.lexeme;
        let value = string
            .parse::<Value>()
            .expect("Wrong number token while parsing.");

        // Generate code to load that value
        self.emit_constant(value);
    }
    fn unary(&mut self) {
        let operator_type = self.parser.previous.token_type.clone();

        // Compile the operand.
        self.parse_precedence(Precedence::Unary);

        // Emit the operator instruction (after the operand: push operand to
        // stack, pop the operand, operate, push the result).
        match operator_type {
            TokenType::Minus => {
                self.emit_byte(OpCode::Negate.into());
            }
            _ => {}
        }
    }

    fn parse_precedence(&mut self, precedence: Precedence) {
        // TODO
    }

    fn expression(&mut self) {
        self.parse_precedence(Precedence::Assignment);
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
