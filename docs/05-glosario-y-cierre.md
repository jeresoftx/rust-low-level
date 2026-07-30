# Glosario y cierre editorial

## Glosario

- **ABI (Application Binary Interface):** acuerdo binario sobre llamadas,
  registros, layout, alineación y retorno entre componentes compilados.
- **Alineación:** múltiplo de bytes desde el que un tipo puede ubicarse según el
  objetivo de compilación.
- **Aliasing:** coexistencia de rutas de acceso a los mismos datos. Rust regula
  las combinaciones de alias mutables para preservar sus garantías.
- **Assembly:** representación textual de instrucciones generadas o escritas
  para una arquitectura concreta. Es evidencia de compilación, no un contrato
  portable de rendimiento.
- **Caché:** niveles de memoria rápida que favorecen ciertos patrones de
  localidad; su comportamiento debe medirse en una carga y plataforma reales.
- **Endianness:** orden en que los bytes de un valor de varios bytes se
  representan en memoria o en un protocolo.
- **FFI (Foreign Function Interface):** frontera para invocar o ser invocado
  por código compilado con otro lenguaje o ABI.
- **Layout:** tamaño, alineación, orden y padding de una representación de
  datos en un objetivo concreto.
- **Ownership:** regla que determina quién administra un valor y cuándo se
  libera su recurso asociado.
- **Padding:** bytes que el compilador puede insertar para satisfacer
  alineación o layout.
- **`repr(C)`:** atributo que solicita reglas de layout compatibles con C para
  una estructura; no define por sí solo un protocolo ni hace segura una llamada
  externa.
- **Slice:** vista prestada de una secuencia contigua que conserva longitud y
  límites en su tipo.
- **`unsafe`:** mecanismo de Rust para operaciones cuyos invariantes no puede
  comprobar el compilador; exige un contrato local y una justificación
  auditable.

## Referencias de estudio

- [The Rust Programming Language](https://doc.rust-lang.org/book/): ownership,
  préstamos, tipos y límites de seguridad.
- [Rustonomicon](https://doc.rust-lang.org/nomicon/): contratos de bajo nivel;
  debe leerse como material de auditoría, no como invitación a adelantar
  `unsafe`.
- [Rust Reference](https://doc.rust-lang.org/reference/): atributos `repr`,
  layout y especificación del lenguaje.
- [Rust FFI Omnibus](https://jakegoulding.com/rust-ffi-omnibus/): ejemplos para
  comparar fronteras FFI después de haber definido el contrato propio.

Las referencias complementan los capítulos, no sustituyen su secuencia: primero
concepto, problema, alternativas e invariantes; después una implementación
mínima y medida.

## Auditoría de cierre

El curso cubre representación y bits, layout y caché, préstamos seguros y
fronteras FFI/assembly. Cada unidad contiene contrato, límites, recorrido,
ejemplos, ejercicios y soluciones orientativas. Los modelos del crate se
mantienen en Rust estable, sin dependencias externas, nightly ni `unsafe`.

La auditoría no declara una revisión humana. El estado editorial continúa en
`draft`: una revisión posterior debe comprobar ejemplos contra la versión de
Rust y plataformas que se publiquen, verificar enlaces y decidir si alguna
frontera real de FFI merece una RFC y autorización separada.

## Lista de verificación editorial

- [x] Cada capítulo explica el porqué antes del cómo.
- [x] Las afirmaciones de layout, caché y assembly declaran sus límites.
- [x] Los ejemplos de código corresponden a APIs existentes del crate.
- [x] Los modelos probados no contienen `unsafe` ni dependencias adicionales.
- [x] El curso conserva estado `draft`; no se marca como revisado o publicado.
