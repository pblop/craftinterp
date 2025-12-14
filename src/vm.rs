use crate::chunk::{Chunk, OpCode};
#[cfg(debug_assertions)]
use crate::debug;

pub struct VM {
    pub chunk: Option<Chunk>,
    pub ip: usize,
}

pub enum InterpretResult {
    Ok,
    CompileError,
    RuntimeError,
}

impl VM {
    pub fn new() -> Self {
        VM { chunk: None, ip: 0 }
    }
    pub fn interpret(&mut self, chunk: Chunk) -> InterpretResult {
        self.chunk = Some(chunk);
        self.ip = 0;
        self.run()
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

        loop {
            let chunk = self.chunk.as_ref().unwrap();
            #[cfg(feature = "debug_trace_execution")]
            debug::disassemble_instruction(chunk, self.ip);
            let raw_opcode = read_byte!(self, chunk);
            match raw_opcode.try_into() {
                Ok(OpCode::Return) => {
                    return InterpretResult::Ok;
                }
                Ok(OpCode::Constant) => {
                    let constant = read_constant!(self, chunk);
                    println!("{}", constant);
                }
                Err(_) => {
                    println!("Unknown opcode {}", raw_opcode);
                    return InterpretResult::RuntimeError;
                }
            }
        }
    }
}
