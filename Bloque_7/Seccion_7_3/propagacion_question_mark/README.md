# Sección 7.3 — Propagación de errores con el operador `?`

## ¿De qué trata este paquete?

Cuando una función llama a otra que puede fallar, escribir un `match` por cada llamada llena el código de ramas y esconde la lógica principal. El operador `?` resuelve eso: si todo va bien extrae el valor y sigue; si hay error, lo devuelve inmediatamente a quien llamó.

Este paquete lee un número desde un archivo usando dos funciones encadenadas y un `main` que también puede fallar. Es el ejemplo mínimo de cómo se propaga un error sin anidar `match`.

## Conceptos clave

**El operador `?`.** Aplicado a un `Result`, desempaqueta `Ok` o hace un `return Err(...)` temprano. Solo puede usarse en funciones cuyo tipo de retorno sea compatible.

```rust
let texto = std::fs::read_to_string("datos.txt")?;
```

**Propagación, no ocultamiento.** `?` no ignora el error: lo transfiere hacia arriba para que alguien con más contexto decida qué hacer.

**Conversión automática con `From`.** Si la función devuelve `Box<dyn Error>`, `?` convierte el error original (`io::Error`, `ParseIntError`, etc.) en el tipo de retorno mediante `From`.

**`Box<dyn Error>`.** Un tipo borrado que puede contener cualquier error que implemente `Error`. Muy útil en `main` y en código de aplicación donde conviven varios tipos de fallo.

**`main` que devuelve `Result`.** Rust permite que `main` tenga firma `fn main() -> Result<(), E>`; si retorna `Err`, se imprime el error y el proceso termina con código distinto de cero.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `propagacion_question_mark` con edición 2021 y sin dependencias. Todo el código está en `src/main.rs`. Se usan dos módulos de la biblioteca estándar:

```rust
use std::error::Error;
use std::fs;
```

La primera función es un envoltorio fino sobre `fs::read_to_string`. El `?` hace el trabajo:

```rust
fn leer_archivo(ruta: &str) -> Result<String, std::io::Error> {
    let contenido = fs::read_to_string(ruta)?;
    Ok(contenido)
}
```

Aquí el tipo de error es concreto: `std::io::Error`. Por eso `?` no necesita convertir nada.

La segunda función encadena dos operaciones que pueden fallar y amplía el tipo de error a `Box<dyn Error>`:

```rust
fn leer_numero_desde_archivo(ruta: &str) -> Result<i32, Box<dyn Error>> {
    let contenido = leer_archivo(ruta)?;
    let numero = contenido.trim().parse::<i32>()?;
    Ok(numero)
}
```

El primer `?` propaga un `io::Error`; el segundo, un `ParseIntError`. Ambos se convierten a `Box<dyn Error>` porque ese tipo implementa `From` para cualquier error compatible. El `trim()` elimina el salto de línea final antes de parsear.

El `main` también usa `?` y devuelve `Result<(), Box<dyn Error>>`:

```rust
fn main() -> Result<(), Box<dyn Error>> {
    fs::write("numero.txt", "128")?;

    let numero = leer_numero_desde_archivo("numero.txt")?;
    println!("Número leído desde archivo: {numero}");

    Ok(())
}
```

Primero escribe el archivo `numero.txt` con el contenido `128` en el directorio desde el que se ejecuta el programa. Luego lo lee y lo convierte. Si cualquier paso falla, el `?` corta la ejecución y `main` devuelve el error. Si todo va bien, se imprime el número y se cierra con `Ok(())`.

El archivo `numero.txt` queda en el directorio de trabajo (la raíz del workspace al usar `cargo run` desde ahí).

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace:

```bash
cargo run -p propagacion_question_mark
```

Salida esperada:

```text
Número leído desde archivo: 128
```

Puedes comprobar la compilación con:

```bash
cargo check -p propagacion_question_mark
```

Para ver la propagación en acción, cambia el contenido escrito a `"abc"` y vuelve a ejecutar: `main` devolverá el `ParseIntError` y el proceso terminará con error. Restaura el valor después.

## Errores comunes y puntos a tener en cuenta

- `?` solo funciona en funciones que devuelven `Result`, `Option` o un tipo compatible; usarlo en una función que devuelve `()` da error de compilación.
- El tipo de error debe poder convertirse al de retorno; si no existe la conversión, añade `impl From<...>` o usa `Box<dyn Error>`.
- No confundas `?` con `unwrap()`: `?` propaga, `unwrap()` hace panic.
- En `main`, devolver `Result<(), Box<dyn Error>>` es cómodo, pero el mensaje que imprime Rust es el `Debug` del error, no tu `Display`; para mensajes amigables conviene manejarlo antes.
- Cuidado con las rutas relativas: `numero.txt` se crea y se lee respecto al directorio actual, no al directorio del paquete.
- El `?` sobre `Option` devuelve `None`; no lo mezcles con `Result` en la misma función sin convertir (`ok_or`, `ok_or_else`).
