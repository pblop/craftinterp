use crate::value::Value;

crate::back_to_enum! {
    #[derive(Debug, Clone, Copy)]
    #[repr(u8)]
    pub enum OpCode {
        Return,
        Constant,
        Negate,
        Nil,
        True,
        False,
        Equal,
        Greater,
        Less,
        Add,
        Subtract,
        Multiply,
        Divide,
        Not,
        Print,
        Pop,
        DefineGlobal,
        GetGlobal,
        SetGlobal,
        GetLocal,
        SetLocal,
        JumpIfFalse,
        Jump,
        Loop,
    }
}

impl OpCode {
    pub fn to_u8(&self) -> u8 {
        let u8_val = *self as u8;
        assert!(
            u8_val as usize <= u8::MAX as usize,
            "OpCode value out of u8 range ({})",
            u8_val
        );
        u8_val
    }
}

impl From<OpCode> for u8 {
    fn from(opcode: OpCode) -> Self {
        opcode.to_u8()
    }
}

#[derive(Debug)]
pub struct Chunk {
    pub code: Vec<u8>,
    pub constants: Vec<Value>,
    pub lines: Vec<usize>,
}

impl Chunk {
    pub fn new() -> Self {
        Chunk {
            code: Vec::new(),
            constants: Vec::new(),
            lines: Vec::new(),
        }
    }

    pub fn write(&mut self, byte: u8, line: usize) {
        self.code.push(byte);
        self.lines.push(line);
    }
    pub fn write_opcode(&mut self, opcode: OpCode, line: usize) {
        self.code.push(opcode.to_u8());
        self.lines.push(line);
    }
    pub fn add_constant(&mut self, value: Value) -> u8 {
        self.constants.push(value);
        match (self.constants.len() - 1).try_into() {
            Ok(idx) => idx,
            Err(_) => panic!(
                "Constant index overflow: too many constants in one chunk ({}, max is 256).",
                self.constants.len()
            ),
        }
    }

    pub fn clear(&mut self) {
        self.code.clear();
        self.constants.clear();
    }
}
