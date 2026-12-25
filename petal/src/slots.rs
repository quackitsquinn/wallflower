use std::hash::Hash;

pub struct ShaderSlots<T> {
    pub slots: Vec<Option<T>>,
}

impl<T> ShaderSlots<T> {
    pub fn new(cap: usize) -> Self {
        Self {
            slots: (0..cap).map(|_| None).collect(),
        }
    }

    pub fn single(at: usize, value: T) -> Self {
        Self {
            slots: {
                let mut v = Vec::from_fn(at + 1, |_| None);
                v[at] = Some(value);
                v
            },
        }
    }

    pub fn set_entry(&mut self, entry: usize, val: T) -> Option<T> {
        self.slots[entry].replace(val)
    }
}

impl<T> Default for ShaderSlots<T> {
    fn default() -> Self {
        Self { slots: vec![] }
    }
}
