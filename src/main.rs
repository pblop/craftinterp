mod chunk;
mod common;
mod debug;

use chunk::{Chunk, OpCode};

fn main() {
    let mut chunk = Chunk::new();
    chunk.write(OpCode::Return.to_u8());
    debug::disassemble_chunk(&chunk, "test chunk");
}
