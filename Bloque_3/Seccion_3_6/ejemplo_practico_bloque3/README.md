# Sección 3.6 — Ejemplo práctico del Bloque 3

## ¿De qué trata este paquete?

Este es el cierre del bloque: un programa que junta casi todo lo anterior. Define
un `struct` para representar estudiantes, guarda sus calificaciones en un `Vec`,
calcula promedios con una función que recibe un slice, mete los resultados en un
`HashMap` y arma un pequeño reporte por consola.

La idea no es aprender algo nuevo, sino ver cómo las piezas encajan: datos con
dueño (`String`, `Vec`), préstamos (`&self`, `&[u32]`), métodos con `impl` y una
consulta por clave.

## Conceptos clave

**1. Struct como modelo de dominio.** `Estudiante` agrupa un nombre y una lista de
notas; cada instancia representa una entidad completa.

```rust
struct Estudiante {
    nombre: String,
    calificaciones: Vec<u32>,
}
```

**2. Función libre que trabaja sobre slice.** `calcular_promedio` no pertenece al
struct; recibe `&[u32]` y sirve para cualquier lista de notas.

**3. Método que delega.** `promedio(&self)` no repite la suma: llama a la función
libre y le pasa una referencia al vector interno.

```rust
fn promedio(&self) -> f64 {
    calcular_promedio(&self.calificaciones)
}
```

**4. Función asociada sobre un slice de instancias.** `mejor_promedio` recibe
`&[Estudiante]`, así que acepta un `Vec` o un array de estudiantes, y se invoca
como `Estudiante::mejor_promedio(&estudiantes)`.

**5. Conversión explícita para dividir.** Los enteros no se dividen como `f64`;
hay que convertir con `as` para no perder los decimales.

```rust
suma as f64 / calificaciones.len() as f64
```

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` solo declara el paquete, sin dependencias: nombre
`ejemplo_practico_bloque3`, versión `0.1.0` y edición `2021`.

En `src/main.rs` se importa el mapa y se define el struct. El `impl` empieza con
la función asociada `nuevo`, que copia el nombre a un `String` y recibe el vector
de notas ya construido:

```rust
fn nuevo(nombre: &str, calificaciones: Vec<u32>) -> Self {
    Self {
        nombre: String::from(nombre),
        calificaciones,
    }
}
```

`promedio` y `resumen` solo leen. `promedio` delega en `calcular_promedio`, y
`resumen` usa `format!` con `{:.2}` y llama a `cantidad_calificaciones`, que
simplemente devuelve `len()`.

La función asociada `mejor_promedio` recorre el slice y se queda con el mayor.
Arranca en `0.0`, lo cual es válido porque las notas son `u32` y los promedios no
pueden ser negativos:

```rust
fn mejor_promedio(estudiantes: &[Estudiante]) -> f64 {
    let mut mejor: f64 = 0.0;
    for estudiante in estudiantes {
        let promedio = estudiante.promedio();
        if promedio > mejor { mejor = promedio; }
    }
    mejor
}
```

Fuera del `impl`, `calcular_promedio` suma con un `for` y convierte antes de
dividir. Ese `as f64` en ambos lados evita la división entera.

En `main` se crea un `Vec<Estudiante>` con `vec![...]`. Se recorre por referencia
para no mover los estudiantes, se imprime el resumen y se guarda el promedio en
el mapa. La clave se clona porque el mapa es dueño de sus claves.

Luego se consulta `"Lorelain"` con `get`, que acepta un `&str` aunque las claves
sean `String`, y se muestra el resultado con `match`. Al final se crea una tupla
de metadatos `(&str, usize)` con el total de estudiantes y se imprime el mejor
promedio.

## Cómo ejecutarlo paso a paso

1. Abre la terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p ejemplo_practico_bloque3
```

3. Salida esperada (el orden es el de `main`):

```text
Ana tiene promedio 91.33, cantidad de calificaciones 3
Luis tiene promedio 77.67, cantidad de calificaciones 3
Sofía tiene promedio 98.33, cantidad de calificaciones 3
Lorelain tiene promedio 99.67, cantidad de calificaciones 3
Promedio consultado de Lorelain: 99.67
Total de estudiantes: 4
Mejor promedio: 99.66666666666667
```

## Errores comunes y puntos a tener en cuenta

- **Prestar y mover a la vez**: al insertar en el mapa hay que clonar el nombre,
  porque `estudiantes` sigue siendo dueño del original.
- **Lista vacía**: `calcular_promedio(&[])` divide entre cero y produce `NaN`;
  valida que haya calificaciones si el dato viene del usuario.
- **Recorrer con `for e in estudiantes`** movería el vector; usa `&estudiantes`
  o `estudiantes.iter()` si lo necesitas después.
- **`get` devuelve `Option`**: sin el `match` no puedes usar el valor; recuerda
  cubrir el caso `None`.
- **El orden del `HashMap` no se garantiza**: no lo uses para reportes ordenados;
  recorre el `Vec` o ordena las claves.
