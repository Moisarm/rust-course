# Sección 3.1 — Arrays, slices y tuplas

## ¿De qué trata este paquete?

En Rust no todo se guarda en una lista que crece sola. A veces sabes de antemano
cuántos elementos tienes (cinco calificaciones, siete días) y a veces solo quieres
*mirar un pedazo* de esos datos sin copiarlos.

Este paquete compara tres herramientas básicas: el **array** (tamaño fijo), el
**slice** (una vista prestada de una parte del array) y la **tupla** (valores que
pueden ser de tipos distintos), usando calificaciones y temperaturas.

## Conceptos clave

**1. Array: tamaño fijo y tipo único.** El número de elementos forma parte del
tipo y se conoce al compilar.

```rust
let calificaciones: [i32; 5] = [95, 88, 76, 100, 84];
let meses = ["enero", "febrero", "marzo"]; // [&str; 3] inferido
```

**2. Slice: una ventana prestada.** No copia nada; apunta a un tramo continuo de
otro dato. Su tipo es `&[T]` y su longitud se conoce al ejecutar.

```rust
let primeras = &calificaciones[0..3]; // &[i32]
```

**3. Rangos semiabiertos.** `0..3` incluye 0, 1 y 2, pero no el 3; `0..=3` sí
incluiría el 3.

```rust
let tres = &calificaciones[0..3];
let tres_inclusivo = &calificaciones[0..=2];
```

**4. Tupla: tipos mezclados y posición fija.** Se accede con `.0`, `.1`, … o se
desestructura con un patrón.

```rust
let perfil: (&str, u8, bool) = ("Ana", 20, true);
let (nombre, edad, activo) = perfil;
println!("{}", perfil.0);
```

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` solo declara el paquete y la edición, sin dependencias:

```toml
[package]
name = "arrays_slices_tuplas"
version = "0.1.0"
edition = "2021"
```

En `src/main.rs` aparece primero una función que recibe un slice y lo imprime con
su longitud. Fíjate en la firma: acepta `&[i32]`, no un array concreto, así que
sirve para cualquier tramo de enteros.

```rust
fn mostrar_slice(nombre: &str, valores: &[i32]) {
    println!("{nombre}: {valores:?}");
    println!("Cantidad de elementos: {}", valores.len());
}
```

Dentro de `main` se crea el array de cinco calificaciones y dos slices con rangos
semiabiertos. Como los slices son préstamos, el array original sigue siendo el
dueño de los datos:

```rust
let calificaciones: [i32; 5] = [95, 88, 76, 100, 84];
let primeras_tres = &calificaciones[0..3];
let ultimas_dos = &calificaciones[3..5];
mostrar_slice("Primeras tres calificaciones", primeras_tres);
```

Después se declara una tupla `(&str, u8, bool)`, se desestructura con
`let (nombre, edad, curso_activo) = ...` y se muestra también el acceso por
posición con `.0`. La segunda mitad del `main` repite la idea con temperaturas:
un array de siete `i32`, dos slices (`0..3` y `3..7`) y una tupla con el nombre
de la ciudad, `temperaturas.len()` y un booleano. Es el mismo patrón con otros
datos.

## Cómo ejecutarlo paso a paso

1. Sitúate en la raíz del workspace `CursoRust` (donde está el `Cargo.toml` con
   `[workspace]`).
2. Ejecuta el paquete con su nombre real:

```bash
cargo run -p arrays_slices_tuplas
```

3. Salida esperada (resumida, en este orden):

```text
Primeras tres calificaciones: [95, 88, 76]
Cantidad de elementos: 3
Últimas dos calificaciones: [100, 84]
Cantidad de elementos: 2
Nombre: Ana
Edad: 20
¿Curso activo?: true
Nombre accedido desde la tupla: Ana
Primer mes registrado: enero
nombre: Berlin
Total de mediciones: 7
Primeras tres mediciones: [20, 18, 25]
Cantidad de elementos: 3
Ultimas cuatro mediciones: [17, 22, 30, 8]
Cantidad de elementos: 4
validez: true
```

## Errores comunes y puntos a tener en cuenta

- **Índice fuera de rango**: `calificaciones[5]` en un array de 5 elementos
  provoca un *panic*. Los índices válidos van de 0 a 4.
- **Confundir `..` con `..=`**: `[0..3]` toma tres elementos; `[0..=3]` toma
  cuatro. Un rango que se pasa del final también hace *panic*.
- **Un array no crece**: no existe `push` para `[i32; 5]`. Si necesitas añadir
  elementos, usa `Vec<T>` (sección 3.3).
- **El slice no es dueño de los datos**: vive mientras el array original siga
  disponible; no puedes modificar el array mientras un slice lo mira.
- **Las tuplas son rígidas**: agregar un elemento cambia el tipo y rompe el
  código que las desestructura. Para muchos campos, un `struct` se lee mejor.
