# Representación y bits

## Concepto y problema

Los valores de un programa son patrones de bits con una interpretación. Entender
esa interpretación permite razonar sobre máscaras, flags y endianness sin
confundir una operación segura de Rust con una propiedad universal del hardware.

## Contrato e invariantes

El modelo trabaja con enteros sin signo y operaciones de máscara: activar,
desactivar y consultar flags. Una máscara solo afecta sus propios bits. Las
conversiones de bytes declaran explícitamente endianness.

## Alternativas y límites

Los bitfields compactos y la serialización manual pueden ahorrar espacio, pero
reducen legibilidad y pueden introducir incompatibilidades. No se usa `unsafe`,
punteros ni layout de estructuras para enseñar estas operaciones.

## Recorrido

```mermaid
flowchart LR
    A[Valor] --> B[Aplicar máscara]
    B --> C[Activar, limpiar o consultar]
    C --> D[Valor resultante]
```

## Ejemplo

```rust
use rust_low_level::bits::{has_flag, set_flag};

let permisos = set_flag(0b0001, 0b0100);
assert!(has_flag(permisos, 0b0100));
```

## Ejercicios y soluciones orientativas

1. Declara flags con nombres. Solución: usa constantes y documenta sus bits.
2. Serializa un `u16`. Solución: elige `to_be_bytes` o `to_le_bytes` en el
   borde del protocolo, nunca según la máquina local.
3. Evalúa un bitfield. Solución: mide claridad y compatibilidad antes de
   compactar; una estructura legible suele ser preferible.
