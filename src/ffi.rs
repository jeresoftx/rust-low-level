//! Modelos seguros para documentar una representación compatible con C.

/// Cabecera de mensaje con una representación de campos definida para C.
///
/// `repr(C)` fija el orden y las reglas de layout de la estructura para la ABI
/// C de la plataforma. No enlaza bibliotecas ni autoriza una llamada FFI.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageHeader {
    pub kind: u16,
    pub payload_len: u16,
    pub request_id: u32,
}

impl MessageHeader {
    /// Construye una cabecera cuyos campos ya tienen tamaños explícitos.
    pub const fn new(kind: u16, payload_len: u16, request_id: u32) -> Self {
        Self {
            kind,
            payload_len,
            request_id,
        }
    }
}
