use crate::{
    chunk::Chunk,
    scanner::{Scanner, TokenType},
};

pub fn compile(source: &str) -> Result<Chunk, ()> {
    let mut scanner = Scanner::new(source);
    let mut line = -1;
    loop {
        let token = scanner.scan_token();
        if (token.line) != line {
            println!("{:4} ", line);
            line = token.line;
        } else {
            print!("   | ");
        }

        println!("{:?} '{}'", token.token_type, token.lexeme);

        if token.token_type == TokenType::Eof {
            break;
        }
    }
    Ok(Chunk::new())
}
