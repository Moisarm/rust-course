# Sección 9.5 — Introducción al diseño de herramientas CLI

## ¿De qué trata este paquete?

Una buena herramienta de terminal no se juzga solo porque “funcione”: debe mostrar ayuda, rechazar usos incorrectos con mensajes claros y no romperse cuando faltan datos. Este paquete convierte esa idea en estructura: `main.rs` queda mínimo y la lógica real vive en `lib.rs`.

Separar el parseo de argumentos, la ayuda y la ejecución permite leer, probar y ampliar cada parte sin tocar las demás.

## Conceptos clave

**1. `main` delgado, biblioteca con la lógica.** El binario solo conecta piezas; el comportamiento vive en `lib.rs` y puede probarse aparte.

**2. Parseo con `Result` en vez de `panic!`.** Un error de uso es esperable y debe informarse: `pub fn desde_args(args: &[String]) -> Result<Self, String>`.

**3. Modelar acciones con un enum.** Cada comando es una variante con sus datos, y el `match` de ejecución queda exhaustivo.

```rust
pub enum Accion {
    Saludar { nombre: String },
    Ayuda,
}
```

**4. Ayuda única y reutilizable.** Una función estática evita repetir el texto en varios sitios: `pub fn ayuda() -> &'static str`.

**5. Errores y resultados en canales distintos.** Los errores van a stderr con `eprintln!`; la ayuda y los resultados, a stdout con `println!`.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` declara el paquete `diseno_cli` (edición 2021, sin dependencias). Con `src/lib.rs` y `src/main.rs`, Cargo genera una biblioteca y un binario con el mismo nombre.

`src/main.rs` es la capa ejecutable:

```rust
use diseno_cli::{ejecutar, Config};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match Config::desde_args(&args) {
        Ok(config) => ejecutar(config),
        Err(error) => {
            eprintln!("Error: {error}");
            println!("{}", Config::ayuda());
        }
    }
}
```

Recolecta los argumentos una vez, delega en `ejecutar` si el parseo tiene éxito y, si falla, muestra el error por stderr y la ayuda por stdout. No hay `panic!`.

`src/lib.rs` define el enum `Accion` y un `Config` que lo envuelve. El campo `accion` es privado: el exterior debe pasar por el parseo. `Config::desde_args` trata el caso sin argumentos como petición de ayuda y el nombre faltante como error:

```rust
pub fn desde_args(args: &[String]) -> Result<Self, String> {
    if args.len() < 2 {
        return Ok(Self { accion: Accion::Ayuda });
    }

    match args[1].as_str() {
        "saludar" => {
            let nombre = args
                .get(2)
                .ok_or_else(|| String::from("Falta el nombre para saludar."))?;

            Ok(Self {
                accion: Accion::Saludar { nombre: nombre.clone() },
            })
        }
        "--help" | "-h" | "ayuda" => Ok(Self { accion: Accion::Ayuda }),
        otro => Err(format!("Comando desconocido: {otro}")),
    }
}
```

- Sin argumentos se muestra la ayuda; no es un error.
- `saludar` toma `args[2]`; si falta, `ok_or_else` da un mensaje accionable.
- Los argumentos extra después del nombre se ignoran.

Finalmente, la ayuda se centraliza y `ejecutar` traduce la acción en salida:

```rust
pub fn ayuda() -> &'static str {
    "Uso:\n  diseno_cli saludar <nombre>\n  diseno_cli --help"
}

pub fn ejecutar(config: Config) {
    match config.accion {
        Accion::Saludar { nombre } => println!("Hola, {nombre}."),
        Accion::Ayuda => println!("{}", Config::ayuda()),
    }
}
```

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`.

1. Ver la ayuda (equivale a `-h`, `ayuda` o ejecutar sin argumentos):

```bash
cargo run -p diseno_cli -- --help
```

```text
Uso:
  diseno_cli saludar <nombre>
  diseno_cli --help
```

2. Saludar:

```bash
cargo run -p diseno_cli -- saludar Ana
```

```text
Hola, Ana.
```

3. Olvidar el nombre devuelve `Error: Falta el nombre para saludar.` y, a continuación, la ayuda. Un comando desconocido, como `cargo run -p diseno_cli -- despedir Ana`, produce `Error: Comando desconocido: despedir` y la misma ayuda. Ambos errores van a stderr.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `--`**: sin él, Cargo se queda con `saludar` y `Ana` en lugar de pasarlos al programa.
- **El nombre debe ir en una sola palabra**: usa comillas para `"Ana María"`.
- **No hay validación del nombre vacío**: `saludar ""` produce `Hola, .`
- **La ayuda dice `diseno_cli`**: al ejecutar con Cargo verás ese nombre, no el comando completo.
- **Campos privados**: no puedes crear `Config` desde fuera; todo pasa por `desde_args`.
- **Argumentos extra silenciosos**: `saludar Ana extra` ignora `extra`.
