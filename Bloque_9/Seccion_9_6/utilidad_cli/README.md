# Sección 9.6 — Ejemplo práctico: utilidad CLI de tareas

## ¿De qué trata este paquete?

Este es el proyecto integrador del bloque: una utilidad de terminal para **agregar**, **listar** y **completar** tareas. Persiste todo en `tareas.txt`, de modo que la información sobrevive entre ejecuciones. Reúne argumentos de línea de comandos, parseo a un enum, archivos y una `main` pequeña que solo conecta piezas.

## Conceptos clave

**1. Comandos como enum con datos.** El `match` obliga a cubrir todos los subcomandos.

```rust
pub enum Comando {
    Agregar { descripcion: String },
    Listar,
    Completar { numero: usize },
}
```

**2. Errores heterogéneos con `Box<dyn Error>`.** Permite devolver errores de E/S y mensajes de texto desde la misma función.

**3. Persistencia en texto plano.** El formato `x|descripcion` evita dependencias y se inspecciona con cualquier editor.

**4. Índices humanos empiezan en 1.** Se resta 1 antes de acceder al vector y se valida el `0` con `checked_sub`.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` define `utilidad_cli` (edición 2021, sin dependencias), con biblioteca (`src/lib.rs`) y binario (`src/main.rs`). La `main` es corta:

```rust
use std::error::Error;
use utilidad_cli::{ejecutar, Config};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    let config = Config::desde_args(&args)?;

    ejecutar(config)?;

    Ok(())
}
```

Los dos `?` delegan: el primero valida los argumentos, el segundo ejecuta el comando. Los errores suben hasta `main` y Rust los reporta como `Error: "..."`.

En `src/lib.rs`, la ruta se fija con `const RUTA_TAREAS: &str = "tareas.txt";` y `desde_args` exige un comando (`args.get(1)`); sin él devuelve “Falta un comando: agregar, listar o completar.”. `agregar` toma `args[2]`, `listar` no necesita datos y `completar` convierte el número:

```rust
let numero = args
    .get(2)
    .ok_or_else(|| String::from("Uso: utilidad_cli completar <numero>"))?
    .parse::<usize>()
    .map_err(|_| String::from("El número de tarea debe ser válido."))?;
```

La persistencia se reparte en funciones pequeñas. Un archivo ausente se trata como lista vacía y cada línea se interpreta con `split_once('|')`:

```rust
fn parsear_tarea(linea: &str) -> Option<Tarea> {
    let (estado, descripcion) = linea.split_once('|')?;

    Some(Tarea {
        completada: estado == "x",
        descripcion: descripcion.to_string(),
    })
}
```

`filter_map` descarta en silencio las líneas sin `|`; solo `x` significa completada y un espacio (`" "`), pendiente.

`guardar_tareas` reescribe el archivo completo con `format!("{estado}|{}", tarea.descripcion)`. `listar_tareas` numera desde 1 y muestra `[x]` o `[ ]`; `completar_tarea` valida con `checked_sub(1)` y `get_mut`; `agregar_tarea` hace `push` de una tarea pendiente. `ejecutar` solo despacha el enum:

```rust
match config.comando {
    Comando::Agregar { descripcion } => agregar_tarea(&descripcion)?,
    Comando::Listar => listar_tareas()?,
    Comando::Completar { numero } => completar_tarea(numero)?,
}
```

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`. `tareas.txt` es relativa: se crea y se lee en el directorio desde el que ejecutas Cargo.

1. Agrega dos tareas (con comillas si tienen espacios) y lístalas:

```bash
cargo run -p utilidad_cli -- agregar "Estudiar Rust"
cargo run -p utilidad_cli -- agregar "Practicar ejercicios"
cargo run -p utilidad_cli -- listar
```

```text
Tarea agregada: Estudiar Rust
Tarea agregada: Practicar ejercicios
1 [ ] Estudiar Rust
2 [ ] Practicar ejercicios
```

2. Marca la primera y vuelve a listar:

```bash
cargo run -p utilidad_cli -- completar 1
cargo run -p utilidad_cli -- listar
```

```text
Tarea 1 marcada como completada.
1 [x] Estudiar Rust
2 [ ] Practicar ejercicios
```

3. Errores (a stderr, con código de salida distinto de cero):

```bash
cargo run -p utilidad_cli
cargo run -p utilidad_cli -- completar 0
cargo run -p utilidad_cli -- completar 99
```

```text
Error: "Falta un comando: agregar, listar o completar."
Error: "El número de tarea debe iniciar en 1."
Error: "No existe una tarea con ese número."
```

## Errores comunes y puntos a tener en cuenta

- **Una palabra por argumento**: sin comillas, `agregar Estudiar Rust` guarda solo `Estudiar`.
- **`completar` usa la numeración visible (1, 2, 3...)**, no índices internos; `0` siempre es inválido.
- **Borrar `tareas.txt` equivale a empezar de cero**; se trata como lista vacía, sin error.
