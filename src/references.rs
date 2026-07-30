//! Operaciones de memoria expresadas con referencias y slices seguros.

/// Separa una slice no vacía en su primer elemento y el resto prestado.
///
/// La firma conserva el vínculo de préstamo con la slice original y representa
/// la posibilidad de estar vacía sin direcciones, longitudes ni `unsafe`.
pub fn head_and_tail<T>(values: &[T]) -> Option<(&T, &[T])> {
    values.split_first()
}
