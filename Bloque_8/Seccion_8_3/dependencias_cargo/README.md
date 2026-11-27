# Sección 8.3 — Dependencias con Cargo

## ¿De qué trata este paquete?

Escribir todo desde cero no siempre es la mejor idea. Cargo permite declarar **dependencias**: librerías externas que descarga y compila por ti. En este paquete se usan `serde` y `serde_json` para convertir un struct de Rust a JSON y luego reconstruirlo.

Piensa en las dependencias como ingredientes que anotas en una receta (`Cargo.toml`); Cargo va al súper, los trae y guarda el ticket exacto en `Cargo.lock`.

## Conceptos clave

**Dependencia**: una crate externa declarada en `[dependencies]`.

```toml
[dependencies]
serde = "1"
```

**Versión semántica**: `"1"` significa compatible con la serie 1.x, no exactamente `1.0.0`.

**Features**: interruptores opcionales de una crate. Aquí `derive` habilita las macros de `serde`.

```toml
serde = { version = "1", features = ["derive"] }
```

**Serializar / deserializar**: convertir datos de Rust a un formato (JSON) y viceversa.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Declara el package con edición 2024 y las dos dependencias. `serde` lleva la feature `derive`; `serde_json` se usa tal cual:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

La primera vez que compiles, Cargo descarga ambas (y sus dependencias transitivas) y registra las versiones exactas en `Cargo.lock`, en la raíz del workspace. Ese archivo hace que las compilaciones sean reproducibles.

### `src/main.rs`

Importa los traits necesarios:

```rust
use serde::{Deserialize, Serialize};
```

Define el struct y deriva los traits. `#[derive(...)]` genera el código de conversión automáticamente:

```rust
#[derive(Debug, Serialize, Deserialize)]
struct Curso {
    nombre: String,
    horas: u32,
    activo: bool,
}
```

En `main` se crea una instancia:

```rust
let curso = Curso {
    nombre: String::from("Rust organizado con Cargo"),
    horas: 12,
    activo: true,
};
```

Luego se serializa a JSON con formato legible:

```rust
let json = serde_json::to_string_pretty(&curso)
    .expect("El curso debería serializarse.");
println!("Curso como JSON:");
println!("{json}");
```

`to_string_pretty` usa sangría y saltos de línea, ideal para leer. El `expect` convierte un posible `Err` en un mensaje claro (en código de producción se suele propagar con `?`).

Después se deserializa el mismo texto a un `Curso` nuevo:

```rust
let curso_recuperado: Curso =
    serde_json::from_str(&json)
        .expect("El JSON debería convertirse a Curso.");

println!("Curso recuperado: {curso_recuperado:?}");
```

El `:?` usa `Debug`, que también se derivó. El ciclo completo demuestra que el JSON contiene toda la información necesaria.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`:

```bash
cargo run -p dependencias_cargo
```

La primera ejecución tarda más porque descarga y compila las dependencias. Salida esperada (resumida):

```text
Curso como JSON:
{
  "nombre": "Rust organizado con Cargo",
  "horas": 12,
  "activo": true
}
Curso recuperado: Curso { nombre: "Rust organizado con Cargo", horas: 12, activo: true }
```

Para revisar solo la compilación:

```bash
cargo check -p dependencias_cargo
```

## Errores comunes y puntos a tener en cuenta

- **Olvidar `features = ["derive"]`**: sin esa feature, `#[derive(Serialize, Deserialize)]` no existe y la compilación falla.
- **No importar los traits**: derivar no basta; hay que traer `Serialize` y `Deserialize` con `use serde::{...}`.
- **Tipos incompatibles con JSON**: JSON no tiene, por ejemplo, claves no textuales arbitrarias; los tipos simples (`String`, números, `bool`, `Vec`, `Option`) funcionan sin problema.
- **Editar `Cargo.lock` a mano**: no se hace. Cargo lo gestiona; sirve para fijar versiones.
- **Versiones demasiado estrictas**: `"=1.0.0"` bloquea actualizaciones de parches. Para aprender, `"1"` es suficiente.
- **`expect` en producción**: aquí es didáctico; en una app real conviene devolver `Result` y usar `?`.
