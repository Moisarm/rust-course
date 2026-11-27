# Sección 8.5 — Workspaces: la librería `workspace_core`

## ¿De qué trata este paquete?

Un **workspace** de Cargo agrupa varios packages que se compilan juntos y comparten un único `Cargo.lock` y una carpeta `target/`. Es útil cuando separas responsabilidades: una librería con la lógica y uno o varios binarios que la consumen.

`workspace_core` es la mitad "librería" de este ejemplo: no tiene `main`, solo funciones reutilizables para normalizar nombres y construir slugs. El binario `workspace_cli` la usa mediante una dependencia local por `path`.

## Conceptos clave

**Workspace**: conjunto de packages declarados en el `Cargo.toml` raíz.

```toml
[workspace]
members = [
    "Bloque_8/Seccion_8_5/workspace_core",
    "Bloque_8/Seccion_8_5/workspace_cli",
]
```

**Crate de librería**: se define en `src/lib.rs`; no se ejecuta, se importa.

```rust
pub fn crear_slug(nombre: &str) -> String { ... }
```

**Dependencia por ruta (`path`)**: enlaza packages locales sin publicarlos en crates.io.

```toml
workspace_core = { path = "../workspace_core" }
```

**API pública**: solo lo marcado `pub` es visible para los consumidores.

```rust
pub fn normalizar_nombre(nombre: &str) -> String
```

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Es deliberadamente corto y no tiene dependencias externas. El comentario aclara su papel dentro del workspace:

```toml
[package]
name = "workspace_core"
version = "0.1.0"
edition = "2024"

[dependencies]
```

Al ser miembro del workspace raíz, no necesita un `[workspace]` propio. `cargo check -p workspace_core` lo compila como librería.

### `src/lib.rs`

La primera función limpia espacios y pasa todo a minúsculas:

```rust
pub fn normalizar_nombre(nombre: &str) -> String {
    nombre.trim().to_lowercase()
}
```

- `trim()` quita espacios (y saltos de línea) al inicio y al final.
- `to_lowercase()` devuelve un `String` nuevo en minúsculas. No modifica el original porque recibe `&str`.

La segunda construye un slug apoyándose en la primera:

```rust
pub fn crear_slug(nombre: &str) -> String {
    normalizar_nombre(nombre).replace(' ', "-")
}
```

`normalizar_nombre` devuelve un `String` temporal; `replace` sustituye cada espacio por un guion. El resultado es algo como `curso-avanzado-de-rust`.

Esta composición es la ventaja de una librería: una función pequeña y probada sirve de base para otra. El archivo **no incluye pruebas** actualmente, así que `cargo test` compila el crate y ejecuta 0 tests; es una buena ocasión para añadir un módulo `#[cfg(test)]`.

Este package se consume desde `workspace_cli` con:

```toml
[dependencies]
workspace_core = { path = "../workspace_core" }
```

Gracias a eso, el binario puede escribir:

```rust
use workspace_core::{crear_slug, normalizar_nombre};
```

## Cómo ejecutarlo paso a paso

`workspace_core` **no tiene binario**, así que `cargo run -p workspace_core` no ejecuta nada útil. Desde la raíz del workspace `CursoRust`, verifica que compila:

```bash
cargo check -p workspace_core
```

Y ejecuta sus pruebas (ahora mismo no hay ninguna):

```bash
cargo test -p workspace_core
```

Para ver la librería en acción, ejecuta el binario que la consume:

```bash
cargo run -p workspace_cli
```

Salida esperada:

```text
Nombre original: '  Curso Avanzado de Rust  '
Nombre normalizado: 'curso avanzado de rust'
Slug: curso-avanzado-de-rust
```

## Errores comunes y puntos a tener en cuenta

- **Buscar un `main.rs`**: esta crate es solo librería. Si necesitas un ejecutable, créalo en otro package o en `src/bin/`.
- **Olvidar `pub`**: una función sin `pub` no es visible desde `workspace_cli`, aunque esté en el mismo workspace.
- **Ruta del `path` mal escrita**: `../workspace_core` es relativa al `Cargo.toml` de `workspace_cli`; si mueves carpetas, actualízala.
- **Esperar tests**: actualmente no hay `#[cfg(test)]`; `cargo test` pasa con 0 pruebas, no porque valide comportamiento.
- **Duplicar lógica en el binario**: si `workspace_cli` reimplementa la normalización, pierdes la ventaja de la librería. Centraliza la lógica aquí.
