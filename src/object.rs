use std::collections::HashMap;

use crate::{chunk::Chunk, value::{Value, ValueDisplay}};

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
    Function {
        arity: usize,
        chunk: Chunk,
        name: ObjHandle // TODO: must be string, but i don't know how to enforce that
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

// Some Object types require a heap to display, so this struct allows us to display them easily.
// NOTE: this could be merged with ValueDisplay.
pub struct ObjectDisplay<'a> {
    object: &'a Object,
    heap: &'a Heap,
}
impl std::fmt::Display for ObjectDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.object {
            Object::String(s) => write!(f, "\"{}\"", s),
            Object::Function { arity: _, chunk: __, name} => {
                let string_obj = self.heap.get(*name);
                match string_obj {
                    Object::String(s) => write!(f, "<fn \"{}\">", s),
                    _ => {
                        eprintln!("Function has no valid string object.");
                        write!(f, "<fn ??>")
                    }
                }
            }
        }
    }
}
impl Heap {
    pub fn display_object<'a>(&'a self, oh: ObjHandle) -> ObjectDisplay<'a> {
        ObjectDisplay {
            object: self.get(oh),
            heap: self,
        }
    }
}
