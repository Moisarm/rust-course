# Sección 11.3 — Documentación de código con `///` y `//!`

## ¿De qué trata este paquete?

Documentar no es adornar el código: es explicar qué hace la API pública, qué
recibe, qué devuelve y cómo se usa. En Rust esa documentación vive en el mismo
archivo y puede convertirse en un sitio HTML navegable, además de servir como
conjunto de pruebas ejecutables.

Este paquete muestra las dos formas de comentario de documentación (`///` para
elementos y `//!` para el crate) y cómo escribir ejemplos que `rustdoc` puede
probar automáticamente.

## Conceptos clave

**1. Comentario `///`.** Documenta el elemento que aparece justo después: una
función, un `struct`, un campo, un módulo. Con `/// Suma dos números.` queda
documentada la función que viene en la línea siguiente.

**2. Comentario `//!`.** Documenta el crate o módulo completo. Suele ir al
principio del archivo y describe el propósito general.

```rust
//! Utilidades para calcular totales.
//!
//! Este crate no tiene dependencias.
```

**3. Markdown dentro de la documentación.** `rustdoc` interpreta títulos,
listas, negritas, enlaces y bloques de código. La sección `# Examples` es una
convención habitual para los ejemplos.

**4. Doc test.** Un bloque de código dentro de `///` se compila y ejecuta con
`cargo test --doc`. Si el ejemplo se rompe, la prueba falla.

```rust
/// ```
/// assert_eq!(2 + 2, 4);
/// ```
pub fn ejemplo() {}
```

`rustdoc` es la herramienta que genera el HTML; `cargo doc --open` lo abre en
el navegador y `--no-deps` omite las dependencias externas.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: paquete `documentacion_codigo`, edición 2021, sin
dependencias. Todo el contenido está en `src/lib.rs`. Tras un bloque `/* ... */`
explicativo, el crate se documenta con `//!`:

```rust
//! Utilidades pequeñas para generar mensajes académicos.
//!
//! Este crate muestra cómo escribir documentación útil para funciones públicas.
```

Luego se define el `struct Curso`. Cada campo tiene su propio `///`, así que el
HTML muestra el significado de `nombre` y `horas`:

```rust
/// Representa un curso con nombre y número de horas.
#[derive(Debug, Clone, PartialEq)]
pub struct Curso {
    /// Nombre visible del curso.
    pub nombre: String,
    /// Duración total del curso en horas.
    pub horas: u32,
}
```

El constructor `Curso::nuevo` recibe los datos y devuelve `Self`. Su
documentación incluye un doc test completo:

```rust
/// ```
/// use documentacion_codigo::Curso;
///
/// let curso = Curso::nuevo("Rust", 20);
/// assert_eq!(curso.nombre, "Rust");
/// assert_eq!(curso.horas, 20);
/// ```
pub fn nuevo(nombre: &str, horas: u32) -> Self {
    Self {
        nombre: nombre.to_string(),
        horas,
    }
}
```

La función `describir_curso` genera un texto con `format!` y también tiene su
ejemplo ejecutable. Este paquete **no tiene pruebas unitarias** ni carpeta
`tests/`: sus pruebas son los dos doc tests de `nuevo` y `describir_curso`.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Genera la documentación y ábrela en el navegador:

```bash
cargo doc -p documentacion_codigo --no-deps --open
```

3. Ejecuta solo los doc tests:

```bash
cargo test -p documentacion_codigo --doc
```

Salida esperada:

```text
running 2 tests
test ... describir_curso (line 57) ... ok
test ... Curso::nuevo (line 37) ... ok

test result: ok. 2 passed; 0 failed; 0 ignored
```

4. Filtra un doc test por el nombre de la función:

```bash
cargo test -p documentacion_codigo --doc describir_curso
```

Los doc tests aparecen con nombres como
`src/lib.rs - describir_curso (line 57)`. Es una librería sin binario, así que
no hay `cargo run`.

## Errores comunes y puntos a tener en cuenta

- **Separar el `///` del elemento.** Debe ir inmediatamente antes; una línea en
  blanco en medio lo convierte en un comentario normal.
- **Doc test sin importar el crate.** El ejemplo se compila como crate externo;
  por eso aparece `use documentacion_codigo::Curso;`.
- **Usar `//!` en cualquier sitio.** Solo es válido al inicio del crate o de un
  módulo, no dentro de una función.
- **Creer que `cargo doc` valida los ejemplos.** Genera HTML, pero no ejecuta
  los doc tests; para eso está `cargo test --doc`.
