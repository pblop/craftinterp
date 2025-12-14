#[derive(Debug, Clone, Copy)]
pub enum OpCode {
    Return = 0,
}

impl OpCode {
    pub fn to_u8(&self) -> u8 {
        *self as u8
    }
}

impl From<OpCode> for u8 {
    fn from(opcode: OpCode) -> Self {
        opcode.to_u8()
    }
}

pub struct Chunk {
    pub code: Vec<u8>,
}

impl Chunk {
    pub fn new() -> Self {
        Chunk { code: Vec::new() }
    }

    pub fn write(&mut self, byte: u8) {
        self.code.push(byte);
    }

    pub fn clear(&mut self) {
        self.code.clear();
    }
}
