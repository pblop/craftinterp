mod chunk;
mod common;
mod debug;
mod value;
mod vm;

use chunk::{Chunk, OpCode};
use vm::VM;

fn main() {
    let mut vm = VM::new();

    let mut chunk = Chunk::new();

    let constant_idx = chunk.add_constant(1.2);
    chunk.write_opcode(OpCode::Constant, 123);
    chunk.write(constant_idx, 123);

    let constant_idx = chunk.add_constant(3.4);
    chunk.write_opcode(OpCode::Constant, 123);
    chunk.write(constant_idx, 123);

    chunk.write_opcode(OpCode::Add, 123);

    let constant_idx = chunk.add_constant(5.6);
    chunk.write_opcode(OpCode::Constant, 123);
    chunk.write(constant_idx, 123);

    chunk.write_opcode(OpCode::Divide, 123);
    chunk.write_opcode(OpCode::Negate, 123);
    chunk.write_opcode(OpCode::Return, 123);

    println!("Chunk disassembly:");
    debug::disassemble_chunk(&chunk, "test chunk");

    println!("VM interpretation.");

    let result = vm.interpret(chunk);
    match result {
        vm::InterpretResult::Ok => println!("Interpretation finished successfully."),
        vm::InterpretResult::CompileError => println!("Compile error."),
        vm::InterpretResult::RuntimeError => println!("Runtime error."),
    }
}
