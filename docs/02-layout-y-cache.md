# Layout y caché

## Concepto y problema

El tamaño lógico de los campos no determina por sí solo el tamaño de una
estructura: alignment y padding cambian su layout. Las decisiones deben
medirse en la plataforma objetivo y no inferirse de intuiciones.

## Contrato e invariantes

Los ejemplos usan `size_of` y `align_of` como observación, no como ABI
universal. Reordenar campos puede cambiar padding; toda conclusión declara la
arquitectura y compilador con que se midió.

## Alternativas y límites

`repr(C)` es útil en fronteras ABI, no una optimización genérica. Este bloque
no usa punteros crudos, `unsafe` ni afirma tamaños estables entre plataformas.

## Recorrido

```mermaid
flowchart LR
    A[Campos lógicos] --> B[Requisitos de alineación]
    B --> C[Padding insertado por el compilador]
    C --> D[Tamaño y distribución observados]
    D --> E[Hipótesis de localidad y caché]
```

El diagrama separa dos preguntas que suelen mezclarse. El layout describe cómo
un tipo se representa para una compilación concreta. La caché describe qué tan
próximos se encuentran los datos que un acceso necesitará después. Medir el
primero no prueba el comportamiento de la segunda.

## Medir antes de decidir

El crate expone una observación pequeña y segura:

```rust
use rust_low_level::layout::of;

let word = of::<u32>();
assert_eq!(word.size, 4);
assert!(word.alignment > 0);
```

`of::<T>()` informa el tamaño y la alineación que el compilador asignó a `T`
en la plataforma de compilación. No reserva memoria, no expone direcciones ni
promete una ABI. Es una herramienta para convertir una intuición en una
hipótesis verificable.

Para comparar tipos, registra siempre la plataforma, la versión del compilador
y el modo de compilación. Por ejemplo, el siguiente programa puede revelar
padding, pero su resultado no debe copiarse como una regla general:

```rust
use rust_low_level::layout::of;

#[derive(Debug)]
struct Muestra {
    activo: bool,
    contador: u32,
}

let muestra = of::<Muestra>();
assert!(muestra.size >= of::<bool>().size + of::<u32>().size);
```

La desigualdad es deliberada: enseña el contrato correcto. Rust puede ajustar
la disposición de un tipo sin una representación explícita. El programa no
debe depender del orden físico de sus campos.

## Layout no es rendimiento

Un tipo más pequeño puede reducir tráfico de memoria, pero no es por sí mismo
una optimización. Antes de reordenar campos o compactar estados, formula una
hipótesis concreta: qué recorrido domina, qué datos se consultan juntos y qué
medición permitirá detectar una mejora. Después compara con un benchmark y un
perfil de la carga realista.

También conviene distinguir dos formas de recorrer colecciones:

```rust
#[derive(Debug)]
struct Punto {
    x: f32,
    y: f32,
}

fn suma_x(puntos: &[Punto]) -> f32 {
    puntos.iter().map(|punto| punto.x).sum()
}
```

El ejemplo expresa una intención clara y usa referencias seguras. Decidir si
una estructura de arreglos sería preferible exige datos del acceso real; no se
justifica solo porque suene más cercana a la caché.

## Ejercicios y soluciones orientativas

1. **Observa un tipo propio.** Declara una estructura pequeña y consulta su
   `Layout`. Solución: anota tamaño, alineación, plataforma y versión de Rust;
   no conviertas un único resultado en un contrato portátil.
2. **Propón un reordenamiento.** Escribe qué padding crees que evita y qué
   recorrido podría beneficiarse. Solución: mide primero el layout y después
   crea un benchmark aislado; conserva la alternativa legible si la diferencia
   no es significativa.
3. **Delimita una frontera ABI.** Imagina que una biblioteca C recibirá datos.
   Solución: documenta el ABI y considera `repr(C)` solo en ese borde; no lo
   uses para acelerar estructuras internas sin evidencia.

## Lista de verificación

- [x] El contrato distingue observación de layout y ABI.
- [x] Los ejemplos no usan `unsafe` ni dependen de direcciones.
- [x] Toda afirmación de rendimiento exige hipótesis y medición posterior.
- [x] Los ejercicios declaran límites de portabilidad.
