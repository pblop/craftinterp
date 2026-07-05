mod chunk;
mod common;
mod compiler;
mod debug;
mod object;
mod other;
mod scanner;
mod value;
mod vm;

use std::env;
use std::fs;
use std::process::exit;

use chunk::{Chunk, OpCode};
use vm::VM;

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut vm = VM::new();
    if args.len() == 1 {
        repl(&mut vm);
    } else if args.len() == 2 {
        run_file(&args[1], &mut vm);
    } else {
        eprintln!("Usage: rslox [path]");
        exit(64);
    }

    // let mut vm = VM::new();

    // let mut chunk = Chunk::new();

    // let constant_idx = chunk.add_constant(1.2);
    // chunk.write_opcode(OpCode::Constant, 123);
    // chunk.write(constant_idx, 123);

    // let constant_idx = chunk.add_constant(3.4);
    // chunk.write_opcode(OpCode::Constant, 123);
    // chunk.write(constant_idx, 123);

    // chunk.write_opcode(OpCode::Add, 123);

    // let constant_idx = chunk.add_constant(5.6);
    // chunk.write_opcode(OpCode::Constant, 123);
    // chunk.write(constant_idx, 123);

    // chunk.write_opcode(OpCode::Divide, 123);
    // chunk.write_opcode(OpCode::Negate, 123);
    // chunk.write_opcode(OpCode::Return, 123);

    // println!("Chunk disassembly:");
    // debug::disassemble_chunk(&chunk, "test chunk");

    // println!("VM interpretation.");

    // let result = vm.interpret(chunk);
    // match result {
    //     vm::InterpretResult::Ok => println!("Interpretation finished successfully."),
    //     vm::InterpretResult::CompileError => println!("Compile error."),
    //     vm::InterpretResult::RuntimeError => println!("Runtime error."),
    // }
}

fn run_file(file: &str, vm: &mut VM) {
    let source = match fs::read_to_string(file) {
        Ok(contents) => contents,
        Err(error) => {
            eprintln!("Could not read file {}: {}", file, error);
            exit(74);
        }
    };

    let result = vm.interpret(&source);
    match result {
        vm::InterpretResult::Ok => {}
        vm::InterpretResult::CompileError => exit(65),
        vm::InterpretResult::RuntimeError => exit(70),
    }
}

fn repl(vm: &mut VM) {
    let mut line = String::new();
    loop {
        print!("> ");
        match std::io::stdin().read_line(&mut line) {
            Ok(0) => break, // EOF
            Ok(_) => {
                vm.interpret(&line);
            }
            Err(error) => {
                eprintln!("Error reading line: {}", error);
                break;
            }
        }
    }
}
