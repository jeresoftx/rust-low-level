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
