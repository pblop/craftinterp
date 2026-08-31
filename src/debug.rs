use crate::{
    chunk::{Chunk, OpCode},
    object::Heap,
};

pub fn disassemble_chunk(heap: &Heap, chunk: &Chunk, name: &str) {
    println!("== {} ==", name);
    let mut offset = 0;
    while offset < chunk.code.len() {
        let offset_result = disassemble_instruction(heap, chunk, offset);
        offset = match offset_result {
            Ok(new_offset) => new_offset,
            Err(_) => return,
        }
    }
}

pub fn disassemble_instruction(heap: &Heap, chunk: &Chunk, offset: usize) -> Result<usize, ()> {
    print!("{:04} ", offset);
    if offset > 0 && offset < chunk.lines.len() && chunk.lines[offset] == chunk.lines[offset - 1] {
        print!("   | ");
    } else if offset >= chunk.lines.len() {
        print!("???? ");
        eprintln!(
            " Error: offset ({}) larger than actual lines length ({}).",
            offset,
            chunk.lines.len()
        );
        return Err(());
    } else {
        print!("{:4} ", chunk.lines[offset]);
    }

    let instruction: u8 = chunk.code[offset];
    Ok(match instruction.try_into() {
        Ok(OpCode::Return) => simple_instruction("OP_RETURN", offset),
        Ok(OpCode::Constant) => constant_instruction("OP_CONSTANT", heap, chunk, offset),
        Ok(OpCode::Negate) => simple_instruction("OP_NEGATE", offset),
        Ok(OpCode::Nil) => simple_instruction("OP_NIL", offset),
        Ok(OpCode::True) => simple_instruction("OP_TRUE", offset),
        Ok(OpCode::False) => simple_instruction("OP_FALSE", offset),
        Ok(OpCode::Equal) => simple_instruction("OP_EQUAL", offset),
        Ok(OpCode::Greater) => simple_instruction("OP_GREATER", offset),
        Ok(OpCode::Less) => simple_instruction("OP_LESS", offset),
        Ok(OpCode::Add) => simple_instruction("OP_ADD", offset),
        Ok(OpCode::Subtract) => simple_instruction("OP_SUBTRACT", offset),
        Ok(OpCode::Multiply) => simple_instruction("OP_MULTIPLY", offset),
        Ok(OpCode::Divide) => simple_instruction("OP_DIVIDE", offset),
        Ok(OpCode::Not) => simple_instruction("OP_NOT", offset),
        Ok(OpCode::Print) => simple_instruction("OP_PRINT", offset),
        Ok(OpCode::Pop) => simple_instruction("OP_POP", offset),
        Ok(OpCode::DefineGlobal) => constant_instruction("OP_DEFINE_GLOBAL", heap, chunk, offset),
        Ok(OpCode::GetGlobal) => constant_instruction("OP_GET_GLOBAL", heap, chunk, offset),
        Ok(OpCode::SetGlobal) => constant_instruction("OP_SET_GLOBAL", heap, chunk, offset),
        Ok(OpCode::GetLocal) => byte_instruction("OP_GET_LOCAL", chunk, offset),
        Ok(OpCode::SetLocal) => byte_instruction("OP_SET_LOCAL", chunk, offset),
        Ok(OpCode::JumpIfFalse) => jump_instruction("OP_JUMP_IF_FALSE", 1, chunk, offset),
        Ok(OpCode::Jump) => jump_instruction("OP_JUMP", 1, chunk, offset),
        Ok(OpCode::Loop) => jump_instruction("OP_LOOP", -1, chunk, offset),
        Err(_) => {
            println!("Unknown opcode {}", instruction);
            offset + 1
        }
    })
}

fn simple_instruction(name: &str, offset: usize) -> usize {
    println!("{}", name);
    offset + 1
}
fn constant_instruction(name: &str, heap: &Heap, chunk: &Chunk, offset: usize) -> usize {
    let constant_idx = chunk.code[offset + 1];

    let constant_display: Box<dyn std::fmt::Display> =
        if (constant_idx as usize) < chunk.constants.len() {
            Box::new(heap.display(&chunk.constants[constant_idx as usize]))
        } else {
            eprintln!(
                "Failed to disassemble instruction {} at {}: constant idx is {}, but only {} \
            constants in the chunk.",
                name,
                offset,
                constant_idx,
                chunk.constants.len()
            );
            Box::new("[ERROR]")
        };

    println!("{:<16} {:4} {}", name, constant_idx, constant_display);
    offset + 2
}
fn byte_instruction(name: &str, chunk: &Chunk, offset: usize) -> usize {
    let slot = chunk.code[offset + 1];
    println!("{:<16} {:4}", name, slot);
    offset + 2
}
fn jump_instruction(name: &str, sign: i32, chunk: &Chunk, offset: usize) -> usize {
    let jump = (chunk.code[offset + 1] as u16) << 8 | (chunk.code[offset + 2] as u16);
    println!(
        "{:<16} {:4} -> {}",
        name,
        offset,
        (offset as isize) + 3 + (sign as isize) * (jump as isize)
    );
    offset + 3
}
