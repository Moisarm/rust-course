# Sección 8.2 — Packages y crates

## ¿De qué trata este paquete?

En Rust conviven dos palabras que suenan parecidas: **package** y **crate**. Un *package* es la carpeta con su `Cargo.toml`; dentro puede haber una *crate* de librería y una o varias *crates* binarias. Es como una caja de herramientas: la caja es el package y cada herramienta es un crate.

Este ejemplo crea un package con tres crates: una librería compartida, un binario principal y un segundo binario en `src/bin/`. Ambos binarios usan la misma librería, que es justo la ventaja de separar la lógica.

## Conceptos clave

**Package**: lo define un `Cargo.toml` con `[package]`. Es la unidad que Cargo compila y publica.

**Crate de librería**: `src/lib.rs`. No tiene `main`; expone funciones para que otros las usen.

```rust
pub fn formatear_titulo(titulo: &str) -> String { ... }
```

**Crate binario**: tiene `fn main()`. El principal es `src/main.rs`; los adicionales van en `src/bin/*.rs`.

**Reutilización**: los binarios importan la librería por el nombre del package, no por la ruta del archivo.

## ¿Cómo funciona el código de este paquete?

El manifiesto usa edición 2024, no tiene dependencias externas y declara el package `packages_crates`:

```toml
[package]
name = "packages_crates"
```

### `src/lib.rs` — la librería

Contiene dos funciones públicas y reutilizables. La primera da formato a un título:

```rust
pub fn formatear_titulo(titulo: &str) -> String {
    format!("=== {titulo} ===")
}
```

La segunda cuenta palabras separándolas por espacios en blanco:

```rust
pub fn contar_palabras(texto: &str) -> usize {
    texto.split_whitespace().count()
}
```

`split_whitespace` ignora espacios repetidos y saltos de línea.

### `src/main.rs` — binario principal

Importa las dos funciones y las usa en secuencia:

```rust
use packages_crates::{contar_palabras, formatear_titulo};

fn main() {
    let titulo = formatear_titulo("Aplicación principal");
    let texto = "Rust organiza proyectos usando packages y crates";

    println!("{titulo}");
    println!("Texto: {texto}");
    println!("Cantidad de palabras: {}", contar_palabras(texto));
}
```

El texto tiene 7 palabras, por eso la salida muestra `7`.

### `src/bin/reporte.rs` — binario secundario

Cargo detecta automáticamente este archivo como un binario llamado `reporte`. Reutiliza la misma librería:

```rust
use packages_crates::formatear_titulo;

fn main() {
    let titulo = formatear_titulo("Reporte secundario");

    println!("{titulo}");
    println!("Este binario usa la misma librería del package.");
}
```

No hay `[[bin]]` en el `Cargo.toml`: la convención de `src/bin/` basta.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`, ejecuta el binario principal:

```bash
cargo run -p packages_crates
```

Salida esperada:

```text
=== Aplicación principal ===
Texto: Rust organiza proyectos usando packages y crates
Cantidad de palabras: 7
```

Ejecuta el segundo binario indicando su nombre:

```bash
cargo run -p packages_crates --bin reporte
```

Salida esperada:

```text
=== Reporte secundario ===
Este binario usa la misma librería del package.
```

Puedes listar los binarios y comprobar todo con:

```bash
cargo check -p packages_crates --all-targets
```

## Errores comunes y puntos a tener en cuenta

- **Confundir package con crate**: el package es uno; los crates son tres. `cargo run -p packages_crates` sin `--bin` ejecuta el binario llamado igual que el package.
- **Nombre del binario**: para `src/bin/reporte.rs` se usa `--bin reporte`, sin extensión y sin ruta.
- **Importar la librería por archivo**: se escribe `use packages_crates::...`, no `use crate::lib::...` desde un binario. Cada crate es independiente.
- **`main` en la librería**: no debe existir; si lo pones, no se ejecuta y confunde.
- **Añadir `[[bin]]` innecesario**: solo hace falta si quieres cambiar nombre o ruta; la carpeta `src/bin/` ya funciona por convención.
