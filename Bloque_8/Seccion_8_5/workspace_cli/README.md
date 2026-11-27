# Sección 8.5 — Workspaces: el binario `workspace_cli`

## ¿De qué trata este paquete?

`workspace_cli` es la mitad "aplicación" del ejemplo de workspace. No contiene lógica de negocio propia: solo prepara un nombre, llama a las funciones de la librería `workspace_core` y muestra el resultado por consola.

La idea es separar responsabilidades: la librería sabe *cómo* normalizar y crear slugs; el binario decide *qué* datos usar y *cómo* presentarlos. Así la librería se puede reutilizar en una web, una API o una segunda CLI sin tocar su código.

## Conceptos clave

**Binario**: crate con `fn main()`, el punto de entrada que se ejecuta.

```rust
fn main() { /* ... */ }
```

**Dependencia local por `path`**: usa otro package del disco, sin publicarlo.

```toml
workspace_core = { path = "../workspace_core" }
```

**Importar una crate**: se usa el nombre del package como raíz.

```rust
use workspace_core::{crear_slug, normalizar_nombre};
```

**Workspace**: ambos packages se compilan juntos desde el `Cargo.toml` raíz, compartiendo `target/` y `Cargo.lock`.

**Separación app/librería**: el binario orquesta; la librería implementa.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Declara el package y su única dependencia, que apunta a la carpeta hermana:

```toml
[package]
name = "workspace_cli"
version = "0.1.0"
edition = "2024"

[dependencies]
workspace_core = { path = "../workspace_core" }
```

No hay versión de crates.io ni URL de git: `path` le dice a Cargo que compile el código local. Si `workspace_core` no existiera en esa ruta, la compilación fallaría de inmediato.

### `src/main.rs`

Primero importa las dos funciones públicas:

```rust
use workspace_core::{crear_slug, normalizar_nombre};
```

Luego define el dato de entrada con espacios extra a propósito, para que la normalización tenga algo que limpiar:

```rust
fn main() {
    let nombre = "  Curso Avanzado de Rust  ";
```

Llama a la librería dos veces. Cada llamada devuelve un `String` nuevo e independiente:

```rust
    let normalizado = normalizar_nombre(nombre);
    let slug = crear_slug(nombre);
```

Finalmente imprime los tres valores. Las comillas simples hacen visibles los espacios:

```rust
    println!("Nombre original: '{nombre}'");
    println!("Nombre normalizado: '{normalizado}'");
    println!("Slug: {slug}");
}
```

- `normalizar_nombre` aplica `trim()` y `to_lowercase()`.
- `crear_slug` reutiliza esa normalización y cambia espacios por `-`.
- El `nombre` original sigue intacto porque las funciones reciben `&str`.

Este binario demuestra el flujo típico de un workspace: compilar una librería interna y consumirla como si fuera una crate externa.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`:

```bash
cargo run -p workspace_cli
```

Salida esperada:

```text
Nombre original: '  Curso Avanzado de Rust  '
Nombre normalizado: 'curso avanzado de rust'
Slug: curso-avanzado-de-rust
```

Cargo compila también `workspace_core` porque es dependencia. Para comprobar sin ejecutar:

```bash
cargo check -p workspace_cli
```

Si quieres ver las dos mitades juntas:

```bash
cargo check -p workspace_core -p workspace_cli
```

## Errores comunes y puntos a tener en cuenta

- **Ruta `path` incorrecta**: `../workspace_core` es relativa a este `Cargo.toml`. Si renombras o mueves carpetas, actualízala.
- **Ejecutar desde dentro de la carpeta**: los comandos de esta guía funcionan desde la raíz del workspace. Desde otra ubicación, `-p workspace_cli` puede no encontrar el package.
- **Esperar que el binario contenga la lógica**: si añades reglas de negocio aquí, la librería deja de ser la fuente única. Mantén el cálculo en `workspace_core`.
- **Olvidar `pub` en la librería**: el `use` fallaría con un error de visibilidad; revisa que las funciones sean públicas.
- **Confundir nombre de carpeta con nombre de package**: el identificador para Cargo es `workspace_cli` (el `name` del `Cargo.toml`), no la ruta.
- **Cambiar el nombre del package**: si lo renombras, actualiza también el `use` y la clave en `[dependencies]`.
