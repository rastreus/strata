//! What is worked out once and kept: the maps, the graph, and what follows from them.
//! `std::sync::OnceLock` needs an operating system to wait on, and a console has none. Here
//! two threads that ask first at the same moment both do the work and one answer is kept. The
//! work is a parse of embedded text, so the two are the same.
use alloc::boxed::Box;
use once_cell::race::OnceBox;

pub(crate) struct Once<T>(OnceBox<T>);

impl<T> Once<T> {
    pub(crate) const fn new() -> Self {
        Self(OnceBox::new())
    }

    pub(crate) fn get_or_init(&self, make: impl FnOnce() -> T) -> &T {
        self.0.get_or_init(|| Box::new(make()))
    }
}
