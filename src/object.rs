use crate::value::{Value, ValueDisplay};

// Arena-style heap for object values. The handle is just an index in the Heap.
// Heap owns the Objs.
pub struct Heap {
    objects: Vec<Object>,
}

impl Heap {
    pub fn new() -> Heap {
        Heap {
            objects: Vec::new(),
        }
    }
    pub fn alloc(&mut self, object: Object) -> ObjHandle {
        self.objects.push(object);
        ObjHandle(self.objects.len() - 1)
    }
    pub fn get(&self, handle: ObjHandle) -> &Object {
        &self.objects[handle.0]
    }

    /// Copies the string into heap (clones to make an owned copy, makes an
    /// object, allocs).
    pub fn copy_string(&mut self, string: &str) -> ObjHandle {
        self.alloc(Object::String(string.to_owned()))
    }
    /// Moves the string into heap (takes ownership, makes an object, allocs).
    pub fn take_string(&mut self, string: String) -> ObjHandle {
        self.alloc(Object::String(string))
    }

    pub fn is_string(&self, handle: ObjHandle) -> bool {
        match self.get(handle) {
            Object::String(_) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjHandle(usize);

pub enum Object {
    String(String),
}

impl PartialEq for Object {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::String(a), Self::String(b)) => a == b,
        }
    }
}

impl std::fmt::Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Object::String(s) => write!(f, "\"{}\"", s),
        }
    }
}

impl Object {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Object::String(s) => Some(s.as_str()),
            _ => None,
        }
    }
}
