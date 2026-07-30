//! Observación segura de layout para tipos de Rust.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub size: usize,
    pub alignment: usize,
}
pub fn of<T>() -> Layout {
    Layout {
        size: std::mem::size_of::<T>(),
        alignment: std::mem::align_of::<T>(),
    }
}
