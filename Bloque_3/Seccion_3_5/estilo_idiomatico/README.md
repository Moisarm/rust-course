# Sección 3.5 — Estilo idiomático

## ¿De qué trata este paquete?

Dos programas pueden hacer exactamente lo mismo y, aun así, uno ser mucho más
fácil de leer que el otro. El **estilo idiomático** es el conjunto de costumbres
que la comunidad Rust comparte para que el código se entienda rápido: nombres
claros, funciones pequeñas, constantes con nombre y tipos de parámetro flexibles.

Este paquete es pequeño a propósito. Toma una lista de calificaciones y cuenta
cuántas son aprobatorias, pero lo hace separando responsabilidades en tres
funciones cortas y usando convenciones de nombres coherentes.

## Conceptos clave

**1. `snake_case` para variables y funciones.** Todo en minúsculas con guiones
bajos; los nombres describen la intención, no el tipo.

```rust
fn contar_aprobadas(calificaciones: &[u32]) -> usize { /* ... */ }
let nombre_estudiante = "Sofía";
```

**2. Constantes en `SCREAMING_SNAKE_CASE`.** Valores fijos, con tipo explícito y
fuera de las funciones, para que el «número mágico» tenga nombre.

```rust
const CALIFICACION_MINIMA: u32 = 70;
```

**3. Una función, una responsabilidad.** Una decide si aprueba, otra cuenta y otra
imprime. Así cada pieza se puede probar y reutilizar por separado.

```rust
fn es_aprobatoria(calificacion: u32) -> bool { /* ... */ }
fn imprimir_reporte(nombre: &str, calificaciones: &[u32]) { /* ... */ }
```

**4. Preferir slices en los parámetros.** `&[u32]` acepta arrays, `Vec<u32>` y
otros slices sin obligar a quien llama a convertir nada; por eso las funciones de
este paquete piden `&[u32]` y no `&Vec<u32>`.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` no tiene nada especial; el foco está en el estilo del código:

```toml
[package]
name = "estilo_idiomatico"
version = "0.1.0"
edition = "2021"
```

En `src/main.rs` lo primero es la constante. Al darle tipo `u32` y un nombre
descriptivo, el umbral de aprobación se cambia en un solo lugar:

```rust
const CALIFICACION_MINIMA: u32 = 70;
```

La función `es_aprobatoria` es una comparación pura: recibe un valor, devuelve
`bool`, no imprime ni modifica nada. Es fácil de razonar y de probar:

```rust
fn es_aprobatoria(calificacion: u32) -> bool {
    calificacion >= CALIFICACION_MINIMA
}
```

`contar_aprobadas` recibe un slice y acumula en un contador local. El detalle
idiomático es el `*calificacion`: al iterar sobre `&[u32]`, cada elemento llega
como `&u32`, así que se desreferencia para pasar un `u32` a la función:

```rust
fn contar_aprobadas(calificaciones: &[u32]) -> usize {
    let mut total = 0;
    for calificacion in calificaciones {
        if es_aprobatoria(*calificacion) {
            total += 1;
        }
    }
    total
}
```

La tercera función solo se ocupa de presentar el resultado. Calcula el total con
`len()` y delega el conteo, de modo que no repite lógica:

```rust
fn imprimir_reporte(nombre_estudiante: &str, calificaciones: &[u32]) {
    let aprobadas = contar_aprobadas(calificaciones);
    let total = calificaciones.len();
    println!("Reporte de {nombre_estudiante}");
    println!("Calificaciones aprobatorias: {aprobadas} de {total}");
}
```

Finalmente `main` es casi una receta: define los datos y llama al reporte pasando
el array como slice con `&calificaciones`. De las cinco notas (`90, 65, 78, 100,
58`), aprueban 90, 78 y 100.

## Cómo ejecutarlo paso a paso

1. Sitúate en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p estilo_idiomatico
```

3. Salida esperada:

```text
Reporte de Sofía
Calificaciones aprobatorias: 3 de 5
```

## Errores comunes y puntos a tener en cuenta

- **Pasar `&Vec<u32>` en lugar de `&[u32]`**: funciona, pero es menos flexible.
  El slice acepta más tipos de entrada y no expone operaciones de crecimiento.
- **Olvidar el `*` al iterar por referencia**: `es_aprobatoria(calificacion)` con
  `calificacion: &u32` no compila; el tipo esperado es `u32`.
- **Números mágicos**: repetir `70` en varias comparaciones hace difícil cambiar
  la regla. Una constante con nombre lo resuelve.
- **Nombres genéricos**: `x`, `dato`, `aux` no comunican nada. `calificacion`,
  `aprobadas` y `total` sí.
- **Constantes sin tipo**: conviene anotar `: u32`; además, el estilo pide
  mayúsculas sostenidas para distinguirlas de variables.
