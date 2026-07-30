# Punteros y seguridad

## Concepto y problema

Una referencia de Rust y un puntero crudo no representan el mismo contrato. Una
referencia participa en las reglas de préstamo, validez y aliasing del lenguaje;
un puntero crudo solo conserva una dirección y exige que quien lo use demuestre
esas condiciones por separado. Confundirlos hace que una optimización aparente
traslade el riesgo al resto del programa.

Este capítulo parte de una pregunta de ingeniería: ¿qué información necesita
una operación para acceder a memoria correctamente y quién garantiza cada
invariante? La respuesta predeterminada es expresar esa información con tipos,
referencias y slices seguros.

## Contrato de la unidad

Los modelos de esta fase deben cumplir estas reglas:

- usar referencias, slices, ownership y préstamos para representar acceso;
- conservar toda validez y límites dentro de la API segura;
- explicar el alcance de `unsafe` sin incluir bloques `unsafe` en el crate;
- separar la observación de una dirección de la autorización para acceder a
  ella;
- declarar que una llamada FFI, una desreferenciación cruda o una conversión de
  representación requieren una decisión y auditoría adicionales.

Una función como la siguiente expresa los datos y sus límites en la firma:

```rust
fn primer_byte(bytes: &[u8]) -> Option<u8> {
    bytes.first().copied()
}

assert_eq!(primer_byte(&[7, 9]), Some(7));
assert_eq!(primer_byte(&[]), None);
```

No hace falta una dirección ni una longitud manual para resolver el problema.
El tipo `&[u8]` conserva ambos elementos y limita las operaciones permitidas.

## Invariantes que una frontera insegura debería demostrar

Aunque el curso no ejecuta `unsafe` en esta fase, conviene conocer las pruebas
que una frontera de ese tipo tendría que sostener:

1. la dirección apunta a una región válida durante todo el acceso;
2. la región tiene el tamaño y la alineación esperados para el tipo usado;
3. no se crean alias mutables incompatibles;
4. el valor se inicializó y conserva una representación válida;
5. los datos cruzan una ABI o una representación documentada cuando existe una
   frontera externa.

Estas condiciones no son una lista para memorizar y después ignorar. Son la
razón para preferir una API segura cuando el problema puede expresarse con una.

## Alternativas y límites

`Box<T>`, `Vec<T>`, referencias y slices cubren la mayoría de los problemas de
propiedad, almacenamiento dinámico y recorridos. Elegir una alternativa de más
bajo nivel solo se justifica cuando una medición, una frontera de
interoperabilidad o una restricción de plataforma la hace necesaria.

Este bloque no afirma que sea imposible usar `unsafe`; afirma que no es una
solución predeterminada. Tampoco modela concurrencia, administración manual de
memoria ni punteros nulos. Esos temas requieren contratos y validaciones
propios.

## Recorrido

```mermaid
flowchart LR
    A[Datos propietarios] --> B[Referencia o slice]
    B --> C{¿La firma expresa validez y límites?}
    C -->|Sí| D[Operación segura]
    C -->|No| E[Rediseñar API o documentar frontera]
    E --> F[Auditoría separada de unsafe]
```

La pregunta del diagrama no es si una dirección puede obtenerse, sino si el
llamador puede usar la operación sin tener que reconstruir garantías ocultas.
Una API segura debe hacer imposible, o al menos explícito, el caso sin datos.

## Modelo seguro

El crate representa una operación común sin exponer punteros crudos:

```rust
use rust_low_level::references::head_and_tail;

let values = [10, 20, 30];
let (head, tail) = head_and_tail(&values).expect("la slice no está vacía");

assert_eq!(*head, 10);
assert_eq!(tail, &[20, 30]);
```

`head` y `tail` son préstamos de `values`. No pueden sobrevivir a los datos
que observan y el compilador conserva los límites del resto. Para una entrada
vacía, el resultado es `None`, no una dirección especial que el llamador deba
interpretar.

Una variante útil para una API de lectura es devolver una opción desde el
inicio:

```rust
fn etiqueta(bytes: &[u8]) -> Option<&u8> {
    bytes.first()
}

assert_eq!(etiqueta(&[]), None);
assert_eq!(etiqueta(&[42]), Some(&42));
```

## Cómo decidir en una frontera

Cuando una función recibe una dirección, una longitud o una representación que
Rust no puede verificar, detén la implementación y escribe el contrato. El
contrato debe describir quién posee los datos, cuánto viven, qué alineación
tienen, cómo se evita el aliasing y qué ABI gobierna el intercambio. Si esas
respuestas pueden entrar en una firma segura, vuelve a diseñar la API.

No se debe reemplazar este análisis con conversiones implícitas. Una frontera
auditable es pequeña, tiene pruebas enfocadas y conserva el código inseguro
fuera de la lógica de negocio. Este curso se limita a establecer esa disciplina
porque no hay autorización para introducir `unsafe`.

## Ejercicios y soluciones orientativas

1. **Procesa una entrada opcional.** Diseña una función que tome una slice y
   devuelva su último elemento. Solución: usa `last()` y devuelve `Option<&T>`;
   evita índices si la entrada puede ser vacía.
2. **Explica el préstamo.** ¿Por qué `tail` no puede usarse después de que el
   dueño deje de existir? Solución: ambos valores están ligados al lifetime de
   la slice original; el compilador impide que sobrevivan a sus datos.
3. **Evalúa una firma cruda.** Una biblioteca propone `(ptr, len)`. Solución:
   pide una definición de validez, alineación, ownership y ABI; intenta
   reemplazarla por `&[T]` o `&mut [T]` antes de aceptar una frontera insegura.

## Lista de verificación

- [x] La API segura representa el caso vacío con `Option`.
- [x] El ejemplo conserva ownership, límites y préstamos en los tipos.
- [x] El capítulo distingue una dirección de una autorización de acceso.
- [x] `unsafe` se documenta como frontera auditada, no como atajo.
