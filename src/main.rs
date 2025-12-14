mod chunk;
mod common;
mod debug;
mod value;

use chunk::{Chunk, OpCode};

fn main() {
    let mut chunk = Chunk::new();

    let constant_idx = chunk.add_constant(1.2);
    chunk.write_opcode(OpCode::Constant, 123);
    chunk.write(constant_idx, 123);

    chunk.write_opcode(OpCode::Return, 123);
    debug::disassemble_chunk(&chunk, "test chunk");
}
