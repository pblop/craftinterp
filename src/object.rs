use std::collections::HashMap;

use crate::value::{Value, ValueDisplay};

// Arena-style heap for object values. The handle is just an index in the Heap.
// Heap owns the Objs.
pub struct Heap {
    objects: Vec<Object>,
    // For now String's are duplicates, it might be interesting to make them
    // references to the strings in the objects array (after all they're both
    // owned by this Heap).
    // Also: could use a HashSet, something more similar to what clox does. That
    // would mean having a single object with both the String and the handle,
    // (in clox the handle here is just the pointer, and the object contains the
    // string). If there was a way of having the HashSet look in the objects
    // vector for the strings, that could also be an option to use a HashSet.
    strings: HashMap<String, ObjHandle>,

    pub globals: HashMap<String, Value>,
}

impl Heap {
    pub fn new() -> Heap {
        Heap {
            objects: Vec::new(),
            strings: HashMap::new(),
            globals: HashMap::new(),
        }
    }
    pub fn alloc(&mut self, object: Object) -> ObjHandle {
        self.objects.push(object);
        ObjHandle(self.objects.len() - 1)
    }
    pub fn get(&self, handle: ObjHandle) -> &Object {
        &self.objects[handle.0]
    }
    pub fn get_value(&self, value: &Value) -> Option<&Object> {
        match value {
            Value::Object(h) => Some(self.get(*h)),
            _ => None
        }
    }

    // String functions
    /// Moves the string into heap, and interns the string into `strings` to
    /// prevent multiple copies of the same string from existing in memory.
    fn alloc_string(&mut self, string: String) -> ObjHandle {
        let handle = self.alloc(Object::String(string.clone()));
        self.strings.insert(string, handle);
        handle
    }
    /// Copies the string into heap (clones to make an owned copy, makes an
    /// object, allocs). Checks for interned strings before adding.
    pub fn copy_string(&mut self, string: &str) -> ObjHandle {
        let interned = self.strings.get(string);
        match interned {
            Some(handle) => *handle,
            None => self.alloc_string(string.to_owned()),
        }
    }
    /// Moves the string into heap (takes ownership, makes an object, allocs).
    /// Checks for interned strings before adding.
    pub fn take_string(&mut self, string: String) -> ObjHandle {
        let interned = self.strings.get(&string);
        match interned {
            Some(handle) => *handle,
            None => self.alloc_string(string),
        }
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
