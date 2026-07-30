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
