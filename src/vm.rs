#[cfg(debug_assertions)]
use crate::debug;
use crate::{
    chunk::{Chunk, OpCode},
    compiler::Compiler,
    value::Value,
};

pub const STACK_MAX: usize = 256;

pub struct VM {
    pub chunk: Option<Chunk>,
    pub ip: usize,
    pub value_stack: Vec<Value>,
}

pub enum InterpretResult {
    Ok,
    CompileError,
    RuntimeError,
}

impl VM {
    pub fn new() -> Self {
        VM {
            chunk: None,
            ip: 0,
            value_stack: Vec::with_capacity(STACK_MAX),
        }
    }
    pub fn interpret(&mut self, source: &str) -> InterpretResult {
        match Compiler::new(source).compile() {
            Ok(chunk) => {
                self.chunk = Some(chunk);
                self.ip = 0;
                self.run()
            }
            Err(_) => InterpretResult::CompileError,
        }
    }
    fn print_stack(&self) {
        print!("[ ");
        for value in &self.value_stack {
            print!("{} ", value);
        }
        println!("]");
    }
    fn run(&mut self) -> InterpretResult {
        macro_rules! read_byte {
            ($vm:expr, $chunk:expr) => {{
                let byte = $chunk.code[$vm.ip];
                $vm.ip += 1;
                byte
            }};
        }
        macro_rules! read_constant {
            ($vm:expr, $chunk:expr) => {{
                let byte = $chunk.code[$vm.ip];
                $vm.ip += 1;
                $chunk.constants[byte as usize]
            }};
        }
        macro_rules! binary_op {
            ($vm:expr, $op:tt) => {{
                let b = $vm.value_stack.pop().unwrap();
                let a = $vm.value_stack.pop().unwrap();
                $vm.value_stack.push(a $op b);
            }};
        }

        loop {
            let chunk = self.chunk.as_ref().unwrap();

            if cfg!(feature = "debug_trace_execution") {
                self.print_stack();
                debug::disassemble_instruction(chunk, self.ip);
            }

            let raw_opcode = read_byte!(self, chunk);
            match raw_opcode.try_into() {
                Ok(OpCode::Return) => {
                    self.value_stack.pop();
                    println!();
                    return InterpretResult::Ok;
                }
                Ok(OpCode::Constant) => {
                    let constant = read_constant!(self, chunk);
                    self.value_stack.push(constant);
                }
                Ok(OpCode::Negate) => {
                    let value = self.value_stack.pop().unwrap();
                    self.value_stack.push(-value);
                }
                Ok(OpCode::Add) => {
                    binary_op!(self, +);
                }
                Ok(OpCode::Subtract) => {
                    binary_op!(self, -);
                }
                Ok(OpCode::Multiply) => {
                    binary_op!(self, *);
                }
                Ok(OpCode::Divide) => {
                    binary_op!(self, /);
                }
                Err(_) => {
                    println!("Unknown opcode {}", raw_opcode);
                    return InterpretResult::RuntimeError;
                }
            }
        }
    }
}
