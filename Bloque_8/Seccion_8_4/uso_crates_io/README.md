# Sección 8.4 — Uso de crates.io

## ¿De qué trata este paquete?

[crates.io](https://crates.io) es el repositorio público de librerías de Rust. En lugar de programar cada utilidad, buscas una crate, la añades a `Cargo.toml` y la usas. Este paquete integra `regex` para validar correos con una expresión regular sencilla.

Además de enseñar la integración, el código incluye una lista de criterios para decidir **si vale la pena** adoptar una crate: documentación, actividad, adopción y licencia.

## Conceptos clave

**Crate externa**: una librería publicada que Cargo descarga. Se declara en `[dependencies]`.

```toml
[dependencies]
regex = "1"
```

**Expresión regular**: un patrón de texto. `regex` lo compila y lo usa para buscar o validar.

```rust
let patron = Regex::new(r"^\w+@\w+\.\w+$")?;
```

**Cadena cruda (`r"..."`)**: evita escapar las barras invertidas típicas de las regex.

```rust
r"^[\w\.-]+@[\w\.-]+\.\w+$"
```

**Compilar una vez, usar muchas**: crear la `Regex` tiene coste; lo ideal es reutilizarla en lugar de recompilarla en cada llamada.

**Evaluar una crate**: mirar documentación, fecha de actualización, descargas, licencia y si realmente simplifica el problema.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Manifiesto mínimo con una sola dependencia externa:

```toml
[package]
name = "uso_crates_io"
version = "0.1.0"
edition = "2024"

[dependencies]
regex = "1"
```

Al compilar por primera vez, Cargo descarga `regex` y sus dependencias transitivas, y anota las versiones resueltas en `Cargo.lock` (en la raíz del workspace).

### `src/main.rs`

Se importa el tipo principal de la crate:

```rust
use regex::Regex;
```

La función de validación compila el patrón y comprueba si el texto coincide:

```rust
fn es_email_basico(texto: &str) -> bool {
    let patron = Regex::new(r"^[\w\.-]+@[\w\.-]+\.\w+$")
        .expect("El patrón de regex debería ser válido.");

    patron.is_match(texto)
}
```

Partes del patrón:

- `^` y `$` anclan el inicio y el final: no se aceptan sobras.
- `[\w\.-]+` admite letras, dígitos, guion bajo, punto y guion.
- `@` separa usuario y dominio.
- `\w+$` exige una extensión de letras o dígitos al final.

`Regex::new` devuelve `Result`; como el patrón es una constante conocida, `expect` documenta que un fallo sería un error de programación. `is_match` devuelve `bool`.

En `main` se recorren tres casos de prueba:

```rust
let correos = [
    "ana@example.com",
    "correo_invalido",
    "luis@universidad.edu",
];

for correo in correos {
    if es_email_basico(correo) {
        println!("{correo} parece un correo válido.");
    } else {
        println!("{correo} no parece un correo válido.");
    }
}
```

Nota que la función recompila la regex en cada llamada. Para tres valores es irrelevante; en un bucle grande convendría crearla una vez y pasarla por parámetro.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`:

```bash
cargo run -p uso_crates_io
```

La primera vez Cargo descarga `regex`; después la compilación es más rápida. Salida esperada:

```text
ana@example.com parece un correo válido.
correo_invalido no parece un correo válido.
luis@universidad.edu parece un correo válido.
```

Para comprobar solo la compilación:

```bash
cargo check -p uso_crates_io
```

## Errores comunes y puntos a tener en cuenta

- **Validar correos "de verdad"**: este patrón es básico y didáctico; no cubre todos los casos del estándar. Para producción, considera crates especializadas.
- **Recompilar la regex en bucles**: funciona, pero es ineficiente. Crea la `Regex` una vez y reutilízala.
- **Confundir `is_match` con extraer**: `is_match` solo dice sí/no; para capturar partes se usan `captures`.
- **Escapar barras en la regex**: usa `r"..."` para no escribir `\\w`; es más legible y menos propenso a errores.
- **Añadir crates sin evaluarlas**: revisa documentación, mantenimiento, descargas y licencia antes de meter una dependencia en un proyecto real.
- **Olvidar `Cargo.lock`**: en aplicaciones conviene versionarlo; fija las versiones exactas que se probaron.
