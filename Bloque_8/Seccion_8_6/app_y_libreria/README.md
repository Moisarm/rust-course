# Sección 8.6 — Separación entre aplicación y librería

## ¿De qué trata este paquete?

Un mismo package puede tener una **librería** (`src/lib.rs`) y una **aplicación** (`src/main.rs`). La tentación es escribir todo en `main.rs`, pero eso dificulta las pruebas y la reutilización. Aquí la lógica vive en la librería y el binario solo coordina.

El ejemplo calcula el promedio de unas calificaciones y clasifica el estado académico. Es pequeño, pero suficiente para mostrar por qué `lib.rs` es más fácil de probar.

## Conceptos clave

**Librería (`lib.rs`)**: código reutilizable y testeable, sin `main`.

```rust
pub fn calcular_promedio(calificaciones: &[f64]) -> Option<f64> { ... }
```

**Binario (`main.rs`)**: punto de entrada; idealmente solo entrada, salida y llamadas a la librería.

**`Option`**: representa un resultado que puede no existir. Aquí, una lista vacía no tiene promedio.

```rust
if calificaciones.is_empty() { return None; }
```

**Pruebas unitarias**: módulo `#[cfg(test)]` dentro de la librería, ejecutado con `cargo test`.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

No hay dependencias externas. El paquete produce automáticamente dos crates: la librería y el binario.

### `src/lib.rs`

`calcular_promedio` recibe un slice de `f64` y evita dividir por cero:
```rust
pub fn calcular_promedio(calificaciones: &[f64]) -> Option<f64> {
    if calificaciones.is_empty() {
        return None;
    }

    let suma: f64 = calificaciones.iter().sum();
    Some(suma / calificaciones.len() as f64)
}
```

`iter().sum()` acumula los valores; `len() as f64` convierte la longitud para no hacer división entera. El resultado se envuelve en `Some`.

`estado_academico` traduce el número a una etiqueta usando umbrales:

```rust
pub fn estado_academico(promedio: f64) -> &'static str {
    if promedio >= 90.0 {
        "sobresaliente"
    } else if promedio >= 70.0 {
        "aprobado"
    } else {
        "no aprobado"
    }
}
```

Devuelve `&'static str` porque los textos son literales que viven todo el programa.

Al final, el módulo de pruebas valida dos casos límite:

```rust
#[test]
fn calcula_promedio_de_lista() {
    let calificaciones = [80.0, 90.0, 100.0];
    assert_eq!(calcular_promedio(&calificaciones), Some(90.0));
}

#[test]
fn promedio_de_lista_vacia_es_none() {
    let calificaciones: [f64; 0] = [];
    assert_eq!(calcular_promedio(&calificaciones), None);
}
```

`#[cfg(test)]` hace que este módulo solo se compile al probar.

### `src/main.rs`

Importa la API pública y usa `match` para manejar ambos casos de `Option`:

```rust
use app_y_libreria::{calcular_promedio, estado_academico};

fn main() {
    let calificaciones = [88.0, 92.5, 76.0];

    match calcular_promedio(&calificaciones) {
        Some(promedio) => {
            println!("Promedio: {promedio:.2}");
            println!("Estado: {}", estado_academico(promedio));
        }
        None => println!("No hay calificaciones registradas."),
    }
}
```

`{promedio:.2}` muestra dos decimales. El promedio de `88.0`, `92.5` y `76.0` es `85.5`, así que el estado es `aprobado`.

## Cómo ejecutarlo paso a paso
Desde la raíz del workspace `CursoRust`:

```bash
cargo run -p app_y_libreria
```

Salida esperada:

```text
Promedio: 85.50
Estado: aprobado
```

Ejecuta las pruebas unitarias de la librería:

```bash
cargo test -p app_y_libreria
```

## Errores comunes y puntos a tener en cuenta

- **Poner la lógica en `main.rs`**: se vuelve difícil de probar, porque las pruebas unitarias viven en la librería. Mantén el cálculo en `lib.rs`.
- **Olvidar `pub`**: `main.rs` no puede usar funciones privadas de la librería; deben ser `pub`.
- **Ignorar el `None`**: usar `unwrap()` aquí rompería el programa con una lista vacía; `match` obliga a cubrir ambos casos.
