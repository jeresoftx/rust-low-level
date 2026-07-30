# Plan de implementación de Rust Low Level

**Estado:** draft

**Representación operativa:** [GitHub Project #22](https://github.com/users/jeresoftx/projects/22).

## Objetivo

Entregar un curso y crate educativo para comprender representación de datos,
layout de memoria, caché, bits, punteros, `unsafe`, FFI y assembly desde Rust
estable. Todo ejemplo declara sus límites y no normaliza el uso de `unsafe`.

## Arquitectura de entrega

Cada unidad se divide en especificación, modelo probado y capítulo. Las
unidades son: fundación; representación y bits; layout y caché; punteros y
fronteras `unsafe`; FFI y assembly; cierre editorial.

## Fases

1. **Fundación:** contrato del curso, glosario y crate sin dependencias.
2. **Representación:** enteros, endianness, máscaras y operaciones de bits.
3. **Memoria:** layout, tamaño, alignment, padding y caché como modelo.
4. **Punteros y seguridad:** referencias, ownership en la frontera y análisis
   conceptual de `unsafe`; no se usa `unsafe` sin autorización específica.
5. **Interoperabilidad:** ABI, FFI y assembly como lectura e inspección;
   cualquier llamada externa real queda fuera de alcance sin autorización.
6. **Cierre:** capítulos, ejercicios, soluciones, referencias y auditoría
   editorial en `draft`.

Cada fase tiene tres entregas trazables: especificación, modelo seguro probado
y capítulo. Las fases de punteros/FFI pueden cerrar con una demostración
segura y límites documentados, sin introducir `unsafe` ni dependencias.

## Ruta crítica

Fundación → representación → layout → punteros → `unsafe` → FFI → assembly →
cierre. Ningún bloque usa `unsafe` en el crate sin autorización explícita.

## Criterio de cierre

El curso queda completo en `draft` cuando cada unidad tenga contrato, modelo,
capítulo, Mermaid, ejemplos, ejercicios, soluciones y límites; todos los
issues quedan cerrados por PRs trazables y el Project no tenga pendientes.

## Siguiente bloque recomendado

Fundación: crear el crate, glosario y contrato de representación; no requiere
`unsafe`, nightly ni dependencias externas.
