use std::process::exit;

use crate::{
    chunk::{Chunk, OpCode},
    compiler::Precedence::{Assignment, Equality, Primary},
    debug::disassemble_chunk,
    object::Heap,
    scanner::{Scanner, Token, TokenType},
    value::{NumberType, Value},
};

pub struct Compiler<'c> {
    scanner: Scanner<'c>,
    parser: Parser<'c>,
    compiling_chunk: Option<Chunk>,
    heap: &'c mut Heap,
    locals: Vec<Local<'c>>,
    scope_depth: usize
}

pub struct Parser<'p> {
    current: Token<'p>,
    previous: Token<'p>,
    had_error: bool,
    panic_mode: bool,
}

pub struct Local<'l> {
    name: Token<'l>,
    // TODO: maybe optimize this? I guess option requires a whole another byte,
    // but i don't need the whole usize for depth, at most 1 byte.
    depth: Option<usize>
}

crate::back_to_enum! {
    #[derive(PartialEq, PartialOrd)]
    #[repr(u8)]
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
        Primary,    // never used.
    }
}
impl Precedence {
    /// Increment (tighten) the precedence. Saturates at `Primary`
    pub fn next(self) -> Self {
        let num = self as u8;
        let next_num = (num + 1).clamp(0, Primary as u8);
        Self::try_from(next_num).expect("Tried to increment 'Precedence' enum but failed.")
    }
}

pub struct ParseRule<'pr> {
    prefix: ParseFn<'pr>,
    infix: ParseFn<'pr>,
    precedence: Precedence,
}
// Infix doesn't need the can_assign bool, but we pass it to both prefix and infix functions for
// the possible future in which we need it (for now, only variable() requires it, which is a prefix
// function).
pub type ParseFn<'c> = Option<fn(&mut Compiler<'c>, can_assign: bool)>;

impl<'c> Compiler<'c> {
    pub fn new(source: &'c str, heap: &'c mut Heap) -> Self {
        Compiler {
            scanner: Scanner::new(source),
            parser: Parser {
                current: Token::placeholder(),
                previous: Token::placeholder(),
                had_error: false,
                panic_mode: false,
            },
            compiling_chunk: None,
            heap: heap,
            locals: Vec::new(),
            scope_depth: 0
        }
    }
    pub fn compile(&mut self) -> Result<Chunk, ()> {
        self.compiling_chunk = Some(Chunk::new());
        self.advance();

        while !self.r#match(TokenType::Eof) {
            self.declaration();
        }

        self.end_compiler();

        // clox returns true if everything went well, false if there was an
        // error, and the chunk is returned via an out parameter. I feel like
        // returning a result is more idiomatic in Rust, so we do that instead.
        if self.parser.had_error {
            Err(())
        } else {
            Ok(self
                .compiling_chunk
                .take()
                .expect("Expected created chunk to exist"))
        }
    }

    fn current_offset(&self) -> usize {
        self.compiling_chunk.as_ref().unwrap().code.iter().len()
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
        if self.parser.current.token_type == token_type {
            self.advance();
            return;
        }

        self.error_at_current(message);
    }
    fn check(&mut self, token_type: TokenType) -> bool {
        self.parser.current.token_type == token_type
    }
    fn r#match(&mut self, token_type: TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn emit_byte(&mut self, byte: impl Into<u8>) {
        match &mut self.compiling_chunk {
            Some(chunk) => {
                let previous_line = self.parser.previous.line;
                chunk.write(byte.into(), previous_line);
            }
            None => todo!(),
        }
    }
    fn emit_bytes(&mut self, byte1: impl Into<u8>, byte2: impl Into<u8>) {
        self.emit_byte(byte1);
        self.emit_byte(byte2);
    }
    fn emit_short(&mut self, short: impl Into<u16>) {
        let short_u16 = short.into();
        let hi = ((short_u16 >> 8) & 0xff) as u8;
        let lo = (short_u16 & 0xff) as u8;
        self.emit_bytes(hi, lo);
    }
    fn emit_jump(&mut self, instruction: impl Into<u8>) -> usize {
        self.emit_byte(instruction);
        self.emit_byte(0xff);
        self.emit_byte(0xff);
        // Returns ...?
        // -2 to adjust for the bytecode for the jump offset itself
        self.current_offset() - 2
    }
    fn emit_loop(&mut self, loop_start: usize) {
        self.emit_byte(OpCode::Loop);

        let offset = self.current_offset() - loop_start + 2;
        if offset > u16::MAX as usize {
            self.error("Loop body too large.");
        }

        self.emit_short(offset as u16);
    }
    fn emit_return(&mut self) {
        self.emit_byte(OpCode::Return);
    }
    fn emit_constant(&mut self, value: Value) {
        let constant = self.make_constant(value);
        self.emit_bytes(OpCode::Constant, constant);
    }
    fn patch_jump(&mut self, offset: usize) {
        // -2 to adjust for the bytecode for the jump offset itself
        let jump = self.current_offset() - offset - 2;

        if jump > u16::MAX as usize {
            self.error("Too much code to jump over.");
        }

        let code = &mut self.compiling_chunk.as_mut().unwrap().code;
        code[offset] = ((jump >> 8) & 0xff) as u8;
        code[offset + 1] = (jump & 0xff) as u8;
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
        if cfg!(feature = "debug_print_code") && !self.parser.had_error {
            disassemble_chunk(&self.heap, self.compiling_chunk.as_ref().unwrap(), "code");
        }
    }
    fn begin_scope(&mut self) {
        self.scope_depth += 1;
    }
    fn end_scope(&mut self) {
        self.scope_depth -= 1;

        // The scope is done, we need to clear out its variables from the locals list.
        while self.locals.last().is_some_and(|l| l.depth.is_some_and(|d| d > self.scope_depth)) {
            self.emit_byte(OpCode::Pop);
            self.locals.pop();
        }
    }
    fn resolve_local(&mut self, name: &str) -> Option<usize>{
        for i in (0..self.locals.len()).rev() {
            let local = &self.locals[i];
            if local.name.identifiers_equal_str(name) {
                if local.depth == None {
                    self.error("Can't read local variable in its own initializer.");
                }
                return Some(i);
            }
        }
        None
    }

    fn binary(&mut self, _: bool) {
        let operator_type = self.parser.previous.token_type.clone();

        let rule = Self::get_rule(&operator_type);
        self.parse_precedence(rule.precedence.next());

        match &operator_type {
            TokenType::BangEqual => self.emit_bytes(OpCode::Equal, OpCode::Not),
            TokenType::EqualEqual => self.emit_byte(OpCode::Equal),
            TokenType::Greater => self.emit_byte(OpCode::Greater),
            // a >= b is just !(a < b)
            TokenType::GreaterEqual => self.emit_bytes(OpCode::Less, OpCode::Not),
            TokenType::Less => self.emit_byte(OpCode::Less),
            // a <= b is just !(a > b)
            TokenType::LessEqual => self.emit_bytes(OpCode::Greater, OpCode::Not),
            TokenType::Plus => self.emit_byte(OpCode::Add),
            TokenType::Minus => self.emit_byte(OpCode::Subtract),
            TokenType::Star => self.emit_byte(OpCode::Multiply),
            TokenType::Slash => self.emit_byte(OpCode::Divide),
            _ => unreachable!("Wrong binary operator reached"),
        }
    }
    fn unary(&mut self, _: bool) {
        let operator_type = self.parser.previous.token_type.clone();

        // Compile the operand.
        self.parse_precedence(Precedence::Unary);

        // Emit the operator instruction (after the operand: push operand to
        // stack, pop the operand, operate, push the result).
        match operator_type {
            TokenType::Minus => self.emit_byte(OpCode::Negate),
            TokenType::Bang => self.emit_byte(OpCode::Not),
            _ => {}
        }
    }
    /// Handle expressions grouped within parentheses: `(expression)`
    fn grouping(&mut self, _: bool) {
        // Assume the initial ( has already been consumed.
        // Call back into expression() to compile the expression between the
        // parentheses.
        self.expression();
        // Then parse the closing ).
        self.consume(TokenType::RightParen, "Expect ')' after expression.");
    }
    fn literal(&mut self, _: bool) {
        match self.parser.previous.token_type {
            TokenType::False => self.emit_byte(OpCode::False),
            TokenType::Nil => self.emit_byte(OpCode::Nil),
            TokenType::True => self.emit_byte(OpCode::True),
            _ => unreachable!(),
        }
    }
    fn number(&mut self, _: bool) {
        // Assume the token for the number literal has been consumed and is
        // stored in previous.
        let string = self.parser.previous.lexeme;
        let number = string
            .parse::<NumberType>()
            .expect("Wrong number token while parsing.");

        // Generate code to load that value
        self.emit_constant(Value::Number(number));
    }
    fn string(&mut self, _: bool) {
        // Remove the quotes from the lexeme
        let actual_string = &self.parser.previous.lexeme[1..self.parser.previous.lexeme.len() - 1];
        let obj_handle = self.heap.copy_string(actual_string);
        let value = Value::Object(obj_handle);
        self.emit_constant(value);
    }
    fn and(&mut self, _: bool) {
        let end_jump = self.emit_jump(OpCode::JumpIfFalse);

        self.emit_byte(OpCode::Pop);
        self.parse_precedence(Precedence::And);
        
        self.patch_jump(end_jump);
    }
    fn or(&mut self, _: bool) {
        // if the left side is true (current stack top), we short circuit and 
        // jump to the second part of the expression.
        // NOTE: this could be made shorter with a JumpIfTrue instruction.
        let else_jump = self.emit_jump(OpCode::JumpIfFalse);
        // otherwise, we jump to the end
        let end_jump = self.emit_jump(OpCode::Jump);

        self.patch_jump(else_jump);
        self.emit_byte(OpCode::Pop);

        self.parse_precedence(Precedence::Or);
        self.patch_jump(end_jump);
    }

    fn variable(&mut self, _: bool) {
        self.named_variable(self.parser.previous.lexeme)
    }
    fn named_variable(&mut self, name: &str) {
        let get_op: OpCode;
        let set_op: OpCode;

        let arg: u8 = match self.resolve_local(name) {
            Some(x) => {
                get_op = OpCode::GetLocal;
                set_op = OpCode::SetLocal; 
                x as u8 // NOTE: this may overflow, but it shouldn't (we ensure not too many local
                        // vars on stack)
            },
            None => {
                get_op = OpCode::GetGlobal;
                set_op = OpCode::SetGlobal; 
                self.identifier_constant(name)
            }
        };

        if self.r#match(TokenType::Equal) {
            self.expression();
            self.emit_bytes(set_op, arg);
        } else {
            self.emit_bytes(get_op, arg);
        }
    }

    fn parse_precedence(&mut self, precedence: Precedence) {
        self.advance();

        // can_assign allows us to prevent variable() from making an assignment when we're
        // going up the precedence stack (when parse_precedence starts parsing higher and
        // higher precedences). We only allow assignment when we're at a level <=
        // Assignment. That fixes the parsing of "a * b = c + d;", which, without this,
        // would be parsed as "a * (b = c) + d;", to be "(a * b) = (c + d)"
        let can_assign = precedence <= Precedence::Assignment;

        // First, we concern ourselves with the token we just parsed.
        // "The first token is _always_ part of some kind of prefix expression,
        // by definition" (somehow).
        let previous_rule = Self::get_rule(&self.parser.previous.token_type);
        match previous_rule.prefix {
            Some(prefix_rule) => {
                prefix_rule(self, can_assign);
            }
            None => {
                self.error("Expect expression.");
                return;
            }
        };

        // "After parsing that, which may consume one or more tokens, the prefix
        // expression is done."" We turn to the next token (current).
        // "Now we look for an infix parser for the next token. If we find one,
        // it means the prefix expression we already compiled might be an
        // operand for it. But only if the call to parsePrecedence() has a
        // precedence that is low enough to permit that infix operator."
        // "If the next token is too low precedence, or isn’t an infix operator
        // at all, we’re done."
        while precedence <= Self::get_rule(&self.parser.current.token_type).precedence {
            self.advance();
            // Previous is the previous current (what a sentence).
            // The `self.parser.current.token_type` on top of this block ==
            // `self.parser.previous.token_type` right underneath this comment.
            let new_previous_rule = Self::get_rule(&self.parser.previous.token_type);
            match new_previous_rule.infix {
                Some(infix_rule) => {
                    // "Otherwise, we consume the operator and hand off control
                    // to the infix parser we found. It consumes whatever other
                    // tokens it needs (usually the right operand) and returns
                    // back to parsePrecedence()." We then loop again and again,
                    // going through every infix operator until we hit a
                    // non-infix operator, or an operator with too low precedence.
                    infix_rule(self, can_assign);
                }
                None => {
                    unreachable!(
                        "No infix rule found while parsing with precedence. Token: lexeme: {}, type: {}",
                        &self.parser.previous.lexeme,
                        self.parser.previous.token_type.name()
                    );
                }
            }
        }

        if can_assign && self.r#match(TokenType::Equal) {
            self.error("Invalid assignment target.");
        }
    }
    fn parse_variable(&mut self, error_message: &str) -> u8 {
        self.consume(TokenType::Identifier, error_message);

        self.declare_variable();
        // No need to add the identifier to the constant table, as local
        // variables are not looked up by name.
        if self.scope_depth > 0 { return 0; }

        self.identifier_constant(self.parser.previous.lexeme)
    }
    fn define_variable(&mut self, global: u8) {
        // If we're defining a local variable, we don't actually need to _define_ anything, the
        // value on the stack _is_ the variable.
        if self.scope_depth > 0 { 
            self.mark_initialized();
            return; 
        }

        self.emit_bytes(OpCode::DefineGlobal.to_u8(), global);
    }
    fn mark_initialized(&mut self) {
        let last_local = self.locals.last_mut().unwrap();
        last_local.depth = Some(self.scope_depth);
    }

    // In clox, we pass the token, but here calling this with a token would have
    // both a mutable (&mut self) and an immutable (the token) borrow. So we just
    // pass the name directly "y santas pascuas."
    fn identifier_constant(&mut self, name: &str) -> u8 {
        let value = Value::Object(self.heap.copy_string(name));
        self.make_constant(value)
    }
    /// Record the existence of the variable in the compiler.
    fn declare_variable(&mut self) {
        // This only happens for local variables
        if self.scope_depth == 0 { return; }
        
        let name = self.parser.previous.clone();
        // Current scope is always at the end of the array (locals are appended at the end), so we
        // just need to go from the end of the array backwards. If we reach the start of the array,
        // or the end of the previous scope, we can be certain no locals exist with the current
        // name for the current scope.
        // TODO: does this work for usize? it will never get under 0 right?
        for i in (0..self.locals.len()).rev() {
            let local = &self.locals[i];
            
            if let Some(d) = local.depth && d < self.scope_depth {
                break;
            }

            let id_equal = name.identifiers_equal(&local.name);
            if id_equal {
                self.error("Already a variable with this name in this scope.")
            }
        }
        self.add_local(name);
    }
    fn add_local(&mut self, name: Token<'c>) {
        if self.locals.len() > u8::MAX as usize {
            self.error(format!("Too many local variables in function (max: {})", u8::MAX).as_str());
        }
        self.locals.push(Local {
            name: name,
            depth: None
        })
    }

    fn expression(&mut self) {
        self.parse_precedence(Precedence::Assignment);
    }
    fn declaration(&mut self) {
        if self.r#match(TokenType::Var) {
            self.var_declaration();
        } else {
            self.statement();
        }

        if self.parser.panic_mode {
            self.synchronize();
        }
    }
    fn statement(&mut self) {
        if self.r#match(TokenType::Print) {
            self.print_statement();
        } else if self.r#match(TokenType::For) {
            self.for_statement();
        } else if self.r#match(TokenType::If) {
            self.if_statement();
        } else if self.r#match(TokenType::While) {
            self.while_statement();
        } else if self.r#match(TokenType::LeftBrace){
            self.begin_scope();
            self.block();
            self.end_scope();
        } else {
            self.expression_statement();
        }
    }
    fn block(&mut self) {
        // Parse declarations until we reach the closing brace (or end of file, in the case of a
        // malformed program with a missing closing curly brace).
        while !self.check(TokenType::RightBrace) && !self.check(TokenType::Eof) {
            self.declaration();
        }
        self.consume(TokenType::RightBrace, "Expect '}' after block.");
    }

    fn var_declaration(&mut self) {
        let global = self.parse_variable("Expect variable name.");

        if self.r#match(TokenType::Equal) {
            self.expression();
        } else {
            self.emit_byte(OpCode::Nil.to_u8());
        }

        self.consume(TokenType::Semicolon, "Expect ';' after variable declaration.");
        self.define_variable(global);
    }

    fn print_statement(&mut self) {
        self.expression();
        self.consume(TokenType::Semicolon, "Expect ';' after value.");
        self.emit_byte(OpCode::Print);
    }
    fn expression_statement(&mut self) {
        self.expression();
        self.consume(TokenType::Semicolon, "Expect ';' after value.");
        self.emit_byte(OpCode::Pop);
    }
    fn for_statement(&mut self) {
        self.begin_scope();
        self.consume(TokenType::LeftParen, "Expect '(' after for.");

        // This is the first part: either a variable declaration (var x = 123),
        // an expression, or nothing.

        if self.r#match(TokenType::Semicolon) {
            // No initializer.
        } else if self.r#match(TokenType::Var) {
            self.var_declaration();
        } else {
            // Use expression statement because it also eats the semicolon
            // and pops the result of the expression off the stack.
            self.expression_statement();
        }

        // This is the second part, the condition expression

        let mut loop_start = self.current_offset();
        // If we don't have a semicolon here, we must have a condition expression.
        let exit_jump = if !self.r#match(TokenType::Semicolon) {
            self.expression();
            self.consume(TokenType::Semicolon, "Expect ';' after loop condition.");

            // Jump out of the loop if the condition is false.
            let exit_jump = self.emit_jump(OpCode::JumpIfFalse);
            self.emit_byte(OpCode::Pop); // Condition
            Some(exit_jump)
        } else {
            None
        };
        self.consume(TokenType::Semicolon, "Expect second ';' in for.");
        self.consume(TokenType::RightParen, "Expect ')' after for clauses.");

        // This is the third part, the increment expression. 
        // We jump over the increment, run the body, jump back up to the increment, run it, and
        // then go to the next iteration.
        if !self.r#match(TokenType::RightParen) {
            let body_jump = self.emit_jump(OpCode::Jump);
            let increment_start = self.current_offset();

            self.expression();
            self.emit_byte(OpCode::Pop);
            self.consume(TokenType::RightParen, "Expect ')' after for clauses.");

            self.emit_loop(loop_start);
            loop_start = increment_start;
            self.patch_jump(body_jump);
        }

        self.statement();
        self.emit_loop(loop_start);

        // Exit the loop if the condition is falsy.
        if let Some(offset) = exit_jump {
            self.patch_jump(offset);
            self.emit_byte(OpCode::Pop); // Condition.
        }

        self.end_scope();
    }
    fn if_statement(&mut self) {
        self.consume(TokenType::LeftParen, "Expect '(' after if.");
        self.expression();
        self.consume(TokenType::RightParen, "Expect ')' after if condition.");

        let then_jump = self.emit_jump(OpCode::JumpIfFalse);
        self.emit_byte(OpCode::Pop);
        self.statement();
        self.patch_jump(then_jump);

        self.emit_byte(OpCode::Pop);
        let else_jump = self.emit_jump(OpCode::Jump);
        if self.r#match(TokenType::Else) {
            self.statement();
        }
        self.patch_jump(else_jump);
    }
    fn while_statement(&mut self) {
        let loop_start = self.current_offset();
        self.consume(TokenType::LeftParen, "Expect '(' after while.");
        self.expression();
        self.consume(TokenType::RightParen, "Expect ')' after if condition.");

        let exit_jump = self.emit_jump(OpCode::JumpIfFalse);
        self.emit_byte(OpCode::Pop);
        self.statement();
        self.emit_loop(loop_start);

        self.patch_jump(exit_jump);
        self.emit_byte(OpCode::Pop);
    }

    /// Skip tokens until the next statement boundary, everything is wrong
    /// until then.
    fn synchronize(&mut self) {
        self.parser.panic_mode = false;

        while self.parser.current.token_type != TokenType::Eof {
            // If the previous token was a semicolon that was the statement
            // boundary. We don't want to keep this token, so we exit once
            // we've consumed it.
            if self.parser.previous.token_type == TokenType::Semicolon {
                return;
            }
            // Or also if the next token is in the following list. We want to
            // keep these tokens, so we exit if the current one is in the list
            // (before consuming it).
            match self.parser.current.token_type {
                TokenType::Class
                | TokenType::Fun
                | TokenType::Var
                | TokenType::For
                | TokenType::If
                | TokenType::While
                | TokenType::Print
                | TokenType::Return => return,
                _ => {}
            }

            // If not, keep eating tokens until we hit any of the previous
            // conditions.
            self.advance();
        }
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
        let token = self.parser.current.clone();
        self.error_at(&token, message);
    }
    /// Report an error at the location of the token we just consumed (previous).
    fn error(&mut self, message: &str) {
        // Pull the location out of the previous token and forward to error_at.
        // See comment in error_at_current for why we clone here.
        let token = self.parser.previous.clone();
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


    #[rustfmt::skip]
    const fn get_rule(token_type: &TokenType) -> ParseRule<'c> {
        // The book uses an array here, but match in rust is more readable than
        // the equivalent array (no designated initializer syntax in Rust).
        macro_rules! rule {
            (None, None, $precedence:ident) => {
                ParseRule {
                    prefix: None,
                    infix: None,
                    precedence: Precedence::$precedence,
                }
            };
            ($prefix:ident, None, $precedence:ident) => {
                ParseRule {
                    prefix: Some(Self::$prefix),
                    infix: None,
                    precedence: Precedence::$precedence,
                }
            };
            (None, $infix:ident, $precedence:ident) => {
                ParseRule {
                    prefix: None,
                    infix: Some(Self::$infix),
                    precedence: Precedence::$precedence,
                }
            };
            ($prefix:ident, $infix:ident, $precedence:ident) => {
                ParseRule {
                    prefix: Some(Self::$prefix),
                    infix: Some(Self::$infix),
                    precedence: Precedence::$precedence,
                }
            };
        }
        match token_type {
            TokenType::LeftParen =>    rule!(grouping, None,   None),
            TokenType::RightParen =>   rule!(None,     None,   None),
            TokenType::LeftBrace =>    rule!(None,     None,   None),
            TokenType::RightBrace =>   rule!(None,     None,   None),
            TokenType::Comma =>        rule!(None,     None,   None),
            TokenType::Dot =>          rule!(None,     None,   None),
            TokenType::Minus =>        rule!(unary,    binary, Term),
            TokenType::Plus =>         rule!(None,     binary, Term),
            TokenType::Semicolon =>    rule!(None,     None,   None),
            TokenType::Slash =>        rule!(None,     binary, Factor),
            TokenType::Star =>         rule!(None,     binary, Factor),
            TokenType::Bang =>         rule!(unary,    None,   None),
            TokenType::BangEqual =>    rule!(None,     binary, Equality),
            TokenType::Equal =>        rule!(None,     None,   None),
            TokenType::EqualEqual =>   rule!(None,     binary, Equality),
            TokenType::Greater =>      rule!(None,     binary, Comparison),
            TokenType::GreaterEqual => rule!(None,     binary, Comparison),
            TokenType::Less =>         rule!(None,     binary, Comparison),
            TokenType::LessEqual =>    rule!(None,     binary, Comparison),
            TokenType::Identifier =>   rule!(variable, None,   None),
            TokenType::String =>       rule!(string,   None,   None),
            TokenType::Number =>       rule!(number,   None,   None),
            TokenType::And =>          rule!(None,     and,    And),
            TokenType::Class =>        rule!(None,     None,   None),
            TokenType::Else =>         rule!(None,     None,   None),
            TokenType::False =>        rule!(literal,  None,   None),
            TokenType::For =>          rule!(None,     None,   None),
            TokenType::Fun =>          rule!(None,     None,   None),
            TokenType::If =>           rule!(None,     None,   None),
            TokenType::Nil =>          rule!(literal,  None,   None),
            TokenType::Or =>           rule!(None,     or,     Or),
            TokenType::Print =>        rule!(None,     None,   None),
            TokenType::Return =>       rule!(None,     None,   None),
            TokenType::Super =>        rule!(None,     None,   None),
            TokenType::This =>         rule!(None,     None,   None),
            TokenType::True =>         rule!(literal,  None,   None),
            TokenType::Var =>          rule!(None,     None,   None),
            TokenType::While =>        rule!(None,     None,   None),
            TokenType::Error =>        rule!(None,     None,   None),
            TokenType::Eof =>          rule!(None,     None,   None),
            TokenType::Placeholder =>  rule!(None,     None,   None),
        }
    }
}
