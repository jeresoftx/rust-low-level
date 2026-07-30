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
