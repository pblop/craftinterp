pub type NumberType = f64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Bool(bool),
    Number(NumberType),
    Nil,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Bool(b) => write!(f, "{}", b),
            Value::Number(n) => write!(f, "{}", n),
            Value::Nil => write!(f, "nil"),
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
        }
    }
}
