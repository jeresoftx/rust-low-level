# FFI y assembly

## Concepto y problema

La interoperabilidad no empieza al escribir una declaración externa: empieza al
acordar una frontera. Dos componentes solo pueden intercambiar datos si
comparten una ABI, una representación, reglas de ownership, duración de los
datos y convención de errores. El assembly es otra forma de inspeccionar una
decisión de compilación, no una especificación suficiente del comportamiento
del programa.

Una función puede tener la misma intención en Rust y en C, y aun así ser
incompatible si difieren el layout, los enteros, el calling convention o quién
libera la memoria. La unidad trata FFI como una frontera de alto riesgo que se
diseña y audita antes de ejecutarse.

## Contrato de la unidad

Los ejemplos de esta fase deben:

- describir ABI, layout y ownership antes de cualquier llamada externa;
- usar modelos de datos seguros para enseñar representaciones compatibles;
- distinguir `repr(C)` como contrato de representación de una optimización;
- tratar el assembly como evidencia dependiente del objetivo y compilador;
- excluir llamadas FFI reales, bloques `unsafe`, inline assembly, nightly y
  dependencias externas de este crate.

El alcance deliberado permite aprender a preparar una frontera sin presentar
una llamada externa incompleta como código reutilizable.

## Invariantes de una frontera externa

Antes de enlazar una biblioteca o consumir una función externa, el diseño debe
responder de forma verificable:

1. ¿Qué ABI y plataforma soporta la frontera?
2. ¿Cómo se representa cada campo, incluido tamaño, signo y alineación?
3. ¿Quién crea, conserva y libera cada recurso?
4. ¿Qué ocurre ante punteros nulos, buffers vacíos, errores y pánico?
5. ¿Qué hilos pueden acceder y qué garantías de reentrada existen?
6. ¿Cómo se prueba la compatibilidad contra la implementación externa?

Si una de estas respuestas queda implícita, la frontera todavía no está lista
para implementarse.

## Alternativas y límites

Una API nativa de Rust evita costos de interoperabilidad y conserva garantías
del compilador. Un formato de intercambio documentado puede ser preferible a
compartir structs en memoria. Cuando FFI sea imprescindible, la prioridad es
reducir su superficie y envolverla en una API segura, no hacer que el resto del
sistema aprenda a convivir con ella.

Un fragmento de assembly puede ayudar a contrastar una hipótesis de código
generado, pero no reemplaza pruebas, benchmarks ni el contrato del lenguaje. La
salida cambia con el objetivo, las opciones de compilación y versiones del
compilador; toda inspección debe registrar esas condiciones.

## Recorrido

```mermaid
flowchart LR
    A[Necesidad de interoperar] --> B[Definir ABI y datos]
    B --> C[Definir ownership y errores]
    C --> D[Modelo de representación seguro]
    D --> E[Pruebas de compatibilidad]
    E --> F[Franja unsafe mínima y auditada]
    F --> G[Inspección de assembly como evidencia]
```

La parte final del diagrama queda fuera de la implementación actual. Su valor
es dejar claro que una llamada externa no debe ser el primer artefacto del
diseño: aparece después de haber reducido y probado el contrato.

## Modelo de representación

El crate ofrece una cabecera de mensaje cuyo orden y reglas de layout siguen la
ABI C del objetivo. Construirla es completamente seguro:

```rust
use rust_low_level::ffi::MessageHeader;

let header = MessageHeader::new(7, 512, 42);
assert_eq!(header.kind, 7);
assert_eq!(header.payload_len, 512);
assert_eq!(header.request_id, 42);
```

`#[repr(C)]` hace explícita la representación de la estructura; no convierte
la estructura en un protocolo completo ni autoriza a pasarla a una biblioteca.
El protocolo todavía debe acordar endianness, versiones, ownership y manejo de
errores. Las pruebas del crate verifican el layout observado para su objetivo,
no una promesa que sustituya la matriz de plataformas soportadas.

## Inspección responsable de assembly

La inspección debe partir de una pregunta acotada, por ejemplo: "¿la función
conserva una asignación inesperada en `release`?". Compila el objetivo y modo
que representan la carga real, conserva el comando y la versión del
compilador, y compara únicamente los fragmentos pertinentes. Después valida la
hipótesis con un benchmark y un perfil.

Un listado más corto no implica menor latencia, menor consumo ni corrección.
Las decisiones de optimización continúan necesitando una entrada realista,
medición repetible y un criterio para revertirlas.

## Ejercicios y soluciones orientativas

1. **Diseña una cabecera.** Propón campos para versión, tipo y longitud.
   Solución: usa enteros de tamaño fijo, documenta el orden de bytes y evita
   `usize`, cuyo tamaño depende de la plataforma.
2. **Audita ownership.** Una función externa devuelve un buffer. Solución:
   documenta quién lo libera, con qué función y cuándo; no lo representes como
   un `Vec` hasta que el contrato justifique su allocator y longitud.
3. **Formula una inspección.** Quieres saber si un bucle fue vectorizado.
   Solución: fija objetivo, optimización y versión; registra el assembly como
   evidencia y confirma el impacto con mediciones, no solo con su apariencia.

## Lista de verificación

- [x] ABI, representación y ownership se definen antes de una llamada externa.
- [x] El modelo usa enteros de tamaño explícito y `repr(C)` documentado.
- [x] Assembly se trata como evidencia dependiente del objetivo.
- [x] No se introduce `unsafe`, inline assembly, nightly ni dependencias.
