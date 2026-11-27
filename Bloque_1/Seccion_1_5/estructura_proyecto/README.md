# Sección 1.5 — Estructura básica de un proyecto Rust

## ¿De qué trata este paquete?

Aquí se muestra cómo se organiza un proyecto de Rust cuando separamos la **lógica reutilizable** de la **aplicación que se ejecuta**. El paquete tiene dos archivos importantes dentro de `src/`:

- `lib.rs`: contiene funciones que podrían reutilizarse desde otros programas.
- `main.rs`: es el programa ejecutable, que usa una de esas funciones.

Es parecido a separar la "caja de herramientas" (`lib.rs`) del "trabajador que la usa" (`main.rs`).

## Conceptos clave

### Paquete, crate y binario

- **Paquete (*package*)**: la carpeta con su `Cargo.toml`. Puede contener una librería, uno o varios binarios, o ambos.
- **Crate**: la unidad de compilación. Un `src/lib.rs` genera un crate de librería; un `src/main.rs` genera un crate binario.
- **Binario**: el programa que se puede ejecutar desde la terminal.

En este paquete conviven un crate de librería (`lib.rs`) y un crate binario (`main.rs`).

### ¿Qué es una librería?

Una librería es código que **no se ejecuta por sí solo**: ofrece funciones, tipos y módulos para que otros programas los usen. Se reconoce porque el paquete apunta a `src/lib.rs`.

Ventaja: puedes probar y reutilizar la lógica sin depender de la interfaz de terminal.

### La función `main`

Solo los binarios tienen `main`. Es el punto de entrada del programa. Una librería no necesita `main` porque no arranca sola: alguien más la llama.

### Visibilidad con `pub`

Por defecto, los elementos de un módulo son privados. La palabra `pub` los hace visibles desde fuera:

```rust
pub fn nombre_del_curso() -> &'static str {
    "Curso de Rust"
}
```

Sin `pub`, `main.rs` no podría llamar a `nombre_del_curso`.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

```toml
[package]
name = "estructura_proyecto"
version = "0.1.0"
edition = "2024"

[dependencies]
```

- `name` es el nombre del paquete y también el nombre con el que se importa la librería desde `main.rs`.
- `edition = "2024"` indica la edición del lenguaje.
- `[dependencies]` está vacío: el paquete no necesita crates externas.

### `src/lib.rs`

```rust
pub fn nombre_del_curso() -> &'static str {
    "Curso de Rust"
}

pub fn mensaje_de_bienvenida() -> String {
    format!("Bienvenida al {}", nombre_del_curso())
}
```

Paso a paso:

1. `nombre_del_curso` devuelve un `&'static str`: una referencia a texto que vive durante todo el programa (por eso `'static`).
2. `mensaje_de_bienvenida` devuelve un `String`: texto propio, creado en tiempo de ejecución.
3. `format!` construye un texto nuevo combinando una plantilla con el resultado de otra función. Es parecido a `println!`, pero en lugar de imprimir, **devuelve** el `String`.
4. Las dos funciones son `pub`, así que son accesibles desde el exterior del crate.

### `src/main.rs`

```rust
use estructura_proyecto::mensaje_de_bienvenida;

fn main() {
    let mensaje = mensaje_de_bienvenida();
    println!("{mensaje}");
}
```

Paso a paso:

1. `use estructura_proyecto::mensaje_de_bienvenida;` trae la función pública desde el crate de librería. El nombre `estructura_proyecto` es el `name` del paquete.
2. `main` llama a la función y guarda el `String` resultante en `mensaje`.
3. `println!("{mensaje}")` imprime el contenido usando una variable dentro de las llaves (interpolación).

La clave didáctica: `main.rs` **no sabe cómo se construye** el saludo; solo pide el resultado. Esa separación facilita cambiar o probar la lógica sin tocar el punto de entrada.

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace** (`CursoRust/`):

1. Revisa el proyecto:

   ```bash
   cargo check -p estructura_proyecto
   ```

2. Ejecútalo:

   ```bash
   cargo run -p estructura_proyecto
   ```

   Salida esperada:

   ```text
   Bienvenida al Curso de Rust
   ```

También puedes ejecutar `cargo run` desde `Bloque_1/Seccion_1_5/estructura_proyecto/`.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `pub`**: si una función de `lib.rs` no es pública, `main.rs` no puede usarla y el compilador lo indica con un error de visibilidad.
- **Confundir `lib.rs` con `main.rs`**: `lib.rs` no se ejecuta solo; si lo intentas con `cargo run` sin binario, Cargo se quejará.
- **Usar el nombre de la carpeta en el `use`**: lo correcto es el `name` del paquete (`estructura_proyecto`), que normalmente coincide con la carpeta, pero no es obligatorio.
- **`format!` no imprime**: devuelve un `String`. Para mostrar texto en pantalla se usa `println!`.
- **`&'static str` no es un `String`**: el primero es una vista fija al texto del binario; el segundo es texto propio que puede crecer y modificarse.
