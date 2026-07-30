# Plan de implementación de Rust Low Level

**Estado:** draft

## Objetivo

Entregar un curso y crate educativo para comprender representación de datos,
layout de memoria, caché, bits, punteros, `unsafe`, FFI y assembly desde Rust
estable. Todo ejemplo declara sus límites y no normaliza el uso de `unsafe`.

## Arquitectura de entrega

Cada unidad se divide en especificación, modelo probado y capítulo. Las
unidades son: fundación; representación y bits; layout y caché; punteros y
fronteras `unsafe`; FFI y assembly; cierre editorial.

## Ruta crítica

Fundación → representación → layout → punteros → `unsafe` → FFI → assembly →
cierre. Ningún bloque usa `unsafe` en el crate sin autorización explícita.

## Criterio de cierre

El curso queda completo en `draft` cuando cada unidad tenga contrato, modelo,
capítulo, Mermaid, ejemplos, ejercicios, soluciones y límites; todos los
issues quedan cerrados por PRs trazables y el Project no tenga pendientes.
