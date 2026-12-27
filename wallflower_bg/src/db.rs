use std::{
    cell::{Cell, UnsafeCell},
    marker,
};

pub struct Db<T> {
    elms: Vec<DbCell<T>>,
}

struct DbCell<T> {
    t: UnsafeCell<T>,
    strong: Cell<usize>,
}

pub struct Ptr<'a, T> {
    cell: *mut DbCell<T>,
    data: marker::PhantomData<&'a T>,
}

pub struct WeakPtr<'a, T> {}
