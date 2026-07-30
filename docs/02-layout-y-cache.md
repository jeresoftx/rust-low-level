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
