#[cfg(debug_assertions)]
use crate::debug;
use crate::{
    chunk::{Chunk, OpCode},
    compiler::Compiler,
    object::{Heap, Object},
    value::Value,
};

pub const STACK_MAX: usize = 256;

pub struct VM {
    pub chunk: Option<Chunk>,
    pub ip: usize,
    pub value_stack: Vec<Value>,
    pub heap: Heap,
}

pub enum InterpretResult {
    Ok,
    CompileError,
    RuntimeError,
}

macro_rules! runtime_error {
    ($vm:expr, $($args:tt)*) => {{
        eprintln!($($args)*);
        if let Some(chunk) = &$vm.chunk {
            let line = chunk.lines[$vm.ip];
            eprintln!("[line {}] in script", line);
        } else {
            eprintln!("[line ??] (Chunk not found while printing a runtime error)");
        }
        $vm.reset_stack();
    }};
}

impl VM {
    pub fn new() -> Self {
        VM {
            chunk: None,
            ip: 0,
            value_stack: Vec::with_capacity(STACK_MAX),
            heap: Heap::new(),
        }
    }
    pub fn reset_stack(&mut self) {
        self.value_stack.clear();
    }
    pub fn interpret(&mut self, source: &str) -> InterpretResult {
        match Compiler::new(source, &mut self.heap).compile() {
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
            print!("{} ", self.heap.display(value));
        }
        println!("]");
    }
    fn peek(&self, distance: usize) -> &Value {
        // bounds check performed by vec automatically.
        &self.value_stack[self.value_stack.len() - 1 - distance]
    }
    fn is_falsy(&self, value: &Value) -> bool {
        match value {
            Value::Bool(b) => !*b,
            Value::Nil => true,
            // This diverges from lox (where all numbers are truthy).
            Value::Number(n) => *n == 0.0,
            // TODO: I'd like to make empty strings falsy.
            _ => false,
        }
    }
    fn concatenate(&mut self) {
        let b_value = self.value_stack.pop().unwrap();
        let a_value = self.value_stack.pop().unwrap();

        let a_str = self.heap.get(a_value.as_object_handle().unwrap());
        let b_str = self.heap.get(b_value.as_object_handle().unwrap());

        match (a_str, b_str) {
            (Object::String(a), Object::String(b)) => {
                let result_str = String::new() + a + b;
                let result = self.heap.take_string(result_str);
                self.value_stack.push(Value::Object(result));
            }
            _ => unreachable!(),
        }
    }
    fn run(&mut self) -> InterpretResult {
        macro_rules! read_byte {
            ($vm:expr, $chunk:expr) => {{
                let byte = $chunk.code[$vm.ip];
                $vm.ip += 1;
                byte
            }};
        }
        macro_rules! read_short {
            ($vm:expr, $chunk:expr) => {{
                let hi = $chunk.code[$vm.ip] as u16;
                let lo = $chunk.code[$vm.ip+1] as u16;
                $vm.ip += 2;
                hi << 8 | lo
            }};
        }
        macro_rules! read_constant {
            ($vm:expr, $chunk:expr) => {{
                let byte = $chunk.code[$vm.ip];
                $vm.ip += 1;
                $chunk.constants[byte as usize]
            }};
        }
        macro_rules! read_string {
            ($vm:expr, $chunk:expr) => {{
                let obj = $vm.heap.get_value(&read_constant!($vm, $chunk)).unwrap();
                match obj {
                    Object::String(s) => s,
                    _ => panic!("Tried to read string but the value on the stack was not a string!")
                }
            }};
        }
        macro_rules! binary_op {
            ($vm:expr, $valueType:expr, $op:tt) => {{
                if !$vm.peek(0).is_number() || !$vm.peek(1).is_number() {
                    runtime_error!($vm, "Operands must be numbers.");
                    return InterpretResult::RuntimeError;
                }
                let b_val = $vm.value_stack.pop().unwrap();
                let a_val = $vm.value_stack.pop().unwrap();

                let a = a_val.as_number().unwrap();
                let b = b_val.as_number().unwrap();
                $vm.value_stack.push($valueType(a $op b));
            }};
        }

        loop {
            let chunk = self.chunk.as_ref().unwrap();

            if cfg!(feature = "debug_trace_execution") {
                self.print_stack();
                debug::disassemble_instruction(&self.heap, chunk, self.ip);
            }

            let raw_opcode = read_byte!(self, chunk);
            match raw_opcode.try_into() {
                Ok(OpCode::Return) => {
                    // Just exit the interpreter
                    return InterpretResult::Ok;
                }
                Ok(OpCode::Constant) => {
                    let constant = read_constant!(self, chunk);
                    self.value_stack.push(constant);
                }
                Ok(OpCode::Nil) => self.value_stack.push(Value::Nil),
                Ok(OpCode::True) => self.value_stack.push(Value::Bool(true)),
                Ok(OpCode::False) => self.value_stack.push(Value::Bool(false)),
                Ok(OpCode::Equal) => {
                    let b = self.value_stack.pop().unwrap();
                    let a = self.value_stack.pop().unwrap();
                    let equal = self.heap.values_equal(&a, &b);
                    self.value_stack.push(Value::Bool(equal));
                }
                Ok(OpCode::Greater) => {
                    binary_op!(self, Value::Bool, >)
                }
                Ok(OpCode::Less) => {
                    binary_op!(self, Value::Bool, <)
                }
                Ok(OpCode::Negate) => match self.peek(0) {
                    Value::Number(_) => {
                        // Not very proud of this code. The alternative would
                        // be:
                        // self.value_stack.pop().unwrap().as_number().unwrap()
                        // and then a Value::as_number() -> Option<Number>
                        // function that must return Option because we can't be
                        // certain that Value is a number generally.
                        let Some(Value::Number(n)) = self.value_stack.pop() else {
                            unreachable!()
                        };
                        self.value_stack.push(Value::Number(-n));
                    }
                    _ => {
                        runtime_error!(self, "Operand must be a number");
                        println!("Operand must be a number");
                        return InterpretResult::RuntimeError;
                    }
                },
                Ok(OpCode::Add) => match (self.peek(0), self.peek(1)) {
                    (Value::Object(a), Value::Object(b)) => {
                        if self.heap.is_string(*a) && self.heap.is_string(*b) {
                            self.concatenate()
                        }
                    }
                    (Value::Number(_), Value::Number(_)) => {
                        let b_val = self.value_stack.pop().unwrap();
                        let a_val = self.value_stack.pop().unwrap();

                        let a = a_val.as_number().unwrap();
                        let b = b_val.as_number().unwrap();
                        self.value_stack.push(Value::Number(a + b));
                    }
                    _ => {
                        runtime_error!(self, "Operands must be two numbers or two strings");
                        return InterpretResult::RuntimeError;
                    }
                },
                Ok(OpCode::Subtract) => {
                    binary_op!(self, Value::Number, -);
                }
                Ok(OpCode::Multiply) => {
                    binary_op!(self, Value::Number, *);
                }
                Ok(OpCode::Divide) => {
                    binary_op!(self, Value::Number, /);
                }
                Ok(OpCode::Not) => {
                    let value = self.value_stack.pop().unwrap();
                    self.value_stack.push(Value::Bool(self.is_falsy(&value)));
                }
                Ok(OpCode::Print) => {
                    let value = self.value_stack.pop().unwrap();
                    println!("{}", self.heap.display(&value));
                }
                Ok(OpCode::Pop) => {
                    self.value_stack.pop();
                }
                Ok(OpCode::DefineGlobal) => {
                    let name = read_string!(self, chunk);
                    self.heap.globals.insert(name.clone(), *self.peek(0));
                    self.value_stack.pop();
                }
                Ok(OpCode::GetGlobal) => {
                    let name = read_string!(self, chunk);
                    match self.heap.globals.get(name) {
                        Some(value) => self.value_stack.push(*value),
                        None => {
                            runtime_error!(self, "Undefined variable '{}'.", name);
                            return InterpretResult::RuntimeError;
                        }
                    }
                }
                Ok(OpCode::SetGlobal) => {
                    let name = read_string!(self, chunk);
                    if !self.heap.globals.contains_key(name) {
                        runtime_error!(self, "Undefined variable '{}'.", name);
                        return InterpretResult::RuntimeError;
                    }
                    self.heap.globals.insert(name.clone(), *self.peek(0));
                }
                Ok(OpCode::GetLocal) => {
                    let slot = read_byte!(self, chunk);
                    self.value_stack.push(self.value_stack[slot as usize]);
                }
                Ok(OpCode::SetLocal) => {
                    let slot = read_byte!(self, chunk);
                    self.value_stack[slot as usize] = *self.peek(0);
                    // We don't pop to leave the value on the top of the stack (the value of the
                    // variable) be the same as the assignment we just did. Assignment is an
                    // expression, and the value of an assignment is the assigned value.
                }
                Ok(OpCode::JumpIfFalse) => {
                    let offset = read_short!(self, chunk);
                    if self.is_falsy(self.peek(0)) {
                        self.ip += offset as usize;
                    }
                }
                Ok(OpCode::Jump) => {
                    let offset = read_short!(self, chunk);
                    self.ip += offset as usize;
                }
                Ok(OpCode::Loop) => {
                    let offset = read_short!(self, chunk);
                    self.ip -= offset as usize;
                }
                Err(_) => {
                    runtime_error!(self, "Unknown opcode {}", raw_opcode);
                    return InterpretResult::RuntimeError;
                }
            }
        }
    }
}
