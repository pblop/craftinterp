use std::rc::Rc;

use crate::object::{Heap, ObjHandle, Object};

pub type NumberType = f64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Bool(bool),
    Number(NumberType),
    Object(ObjHandle),
    Nil,
}

impl Heap {
    pub fn values_equal(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            // For objects we deep-compare (Object implements PartialEq which
            // compares contents).
            (Value::Object(ah), Value::Object(bh)) => self.get(*ah) == self.get(*bh),

            // For the rest, we leave it up to PartialEq which is strict pointer
            // equality.
            (_, _) => a == b,
        }
    }
}

impl Value {
    pub fn variant_eq(&self, b: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(b)
    }
    pub fn is_number(&self) -> bool {
        match self {
            Value::Number(_) => true,
            _ => false,
        }
    }
    pub fn as_number(&self) -> Option<&NumberType> {
        match self {
            Value::Number(n) => Some(n),
            _ => None,
        }
    }
    pub fn is_falsy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Nil => false,
            // This diverges from lox (where all numbers are truthy).
            Value::Number(n) => *n == 0.0,
            _ => true,
        }
    }
}

// Some Value types require a heap to display (notably Object), so this struct
// allows us to display them easily.
pub struct ValueDisplay<'a> {
    value: &'a Value,
    heap: &'a Heap,
}
impl std::fmt::Display for ValueDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.value {
            Value::Bool(b) => write!(f, "{}", b),
            Value::Number(n) => write!(f, "{}", n),
            Value::Object(oh) => {
                let object = self.heap.get(*oh);
                write!(f, "{}", object)
            }
            Value::Nil => write!(f, "nil"),
        }
    }
}
impl Heap {
    pub fn display<'a>(&'a self, v: &'a Value) -> ValueDisplay<'a> {
        ValueDisplay {
            value: v,
            heap: self,
        }
    }
}
