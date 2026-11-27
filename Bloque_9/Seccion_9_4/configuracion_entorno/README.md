# Sección 9.4 — Configuración y variables de entorno

## ¿De qué trata este paquete?

Un programa real recibe información por varias puertas: argumentos al invocarlo, variables de entorno definidas por el sistema o el usuario, y respuestas escritas durante la ejecución. Este paquete muestra las tres y, sobre todo, las mantiene separadas.

La configuración se resuelve al inicio (modo y nombre de usuario) y luego se pide una confirmación interactiva. Esa división evita mezclar “de dónde salen los datos” con “qué hace el programa con ellos”.

## Conceptos clave

**1. Leer variables de entorno con `env::var`.** Devuelve `Result`: la variable puede no existir, y ahí entra el valor por defecto.

```rust
let modo = env::var("MODO_APP").unwrap_or_else(|_| String::from("produccion"));
```

**2. Definir la variable solo para una ejecución.** En shells tipo Unix se antepone `VAR=valor` al comando: `MODO_APP=debug cargo run -p configuracion_entorno`.

**3. Argumentos posicionales opcionales.** `args.get(1)` devuelve `Option`, así se puede usar un valor por defecto sin riesgo de panic.

**4. Separar configuración de interacción.** `Config` se construye una vez; la función que pregunta al usuario no la modifica, solo devuelve una decisión.

**5. Comparar respuestas sin distinguir mayúsculas.** `eq_ignore_ascii_case` acepta `s` y `S` con la misma lógica: `respuesta.trim().eq_ignore_ascii_case("s")`.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` define el paquete `configuracion_entorno` (edición 2021, sin dependencias). Todo vive en `src/main.rs`, que importa entorno y E/S:

```rust
use std::env;
use std::io::{self, Write};

#[derive(Debug)]
struct Config {
    modo: String,
    nombre_usuario: String,
}
```

`Config::desde_entorno_y_args` es el único lugar que decide de dónde salen los valores:

```rust
fn desde_entorno_y_args(args: &[String]) -> Self {
    let modo = env::var("MODO_APP").unwrap_or_else(|_| String::from("produccion"));
    let nombre_usuario = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| String::from("usuario"));

    Self { modo, nombre_usuario }
}
```

- La variable se llama exactamente `MODO_APP`; si no está definida, el modo es `"produccion"`.
- El nombre se toma del primer argumento posterior al binario; si falta, es `"usuario"`.
- No hay validación adicional: cualquier texto en `MODO_APP` se acepta tal cual.

La confirmación interactiva está aislada y devuelve `io::Result<bool>`:

```rust
fn confirmar_ejecucion() -> io::Result<bool> {
    print!("¿Deseas continuar? (s/n): ");
    io::stdout().flush()?;

    let mut respuesta = String::new();
    io::stdin().read_line(&mut respuesta)?;

    Ok(respuesta.trim().eq_ignore_ascii_case("s"))
}
```

El `flush` es necesario porque el mensaje no termina en salto de línea; sin él, el prompt podría quedar oculto mientras se espera la entrada.

`main` une las piezas: recolecta argumentos, construye la configuración, la muestra con `Debug` y solo ejecuta la acción si el usuario confirma:

```rust
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let config = Config::desde_entorno_y_args(&args);

    println!("Configuración cargada: {config:?}");

    if confirmar_ejecucion()? {
        println!("Ejecutando en modo '{}' para {}.", config.modo, config.nombre_usuario);
    } else {
        println!("Ejecución cancelada por el usuario.");
    }

    Ok(())
}
```

La salida de `{config:?}` es la representación de depuración, por ejemplo `Config { modo: "debug", nombre_usuario: "Maeva" }`. Cualquier respuesta distinta de `s` (Enter vacío, `n` o texto arbitrario) cancela la ejecución.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`. El programa **siempre pide confirmación por stdin**, así que conviene pasarla con `printf` o escribirla a mano.

1. Con variable de entorno y nombre por argumento:

```bash
printf 's\n' | MODO_APP=debug cargo run -p configuracion_entorno -- Maeva
```

```text
Configuración cargada: Config { modo: "debug", nombre_usuario: "Maeva" }
¿Deseas continuar? (s/n): Ejecutando en modo 'debug' para Maeva.
```

2. Sin variable de entorno: modo por defecto.

```bash
printf 's\n' | cargo run -p configuracion_entorno -- Ana
```

```text
Configuración cargada: Config { modo: "produccion", nombre_usuario: "Ana" }
¿Deseas continuar? (s/n): Ejecutando en modo 'produccion' para Ana.
```

3. Sin argumento, el nombre por defecto es `usuario` (misma salida, con `nombre_usuario: "usuario"`). Si respondes `n`, verás `Ejecución cancelada por el usuario.`

También puedes ejecutar `MODO_APP=debug cargo run -p configuracion_entorno -- Maeva` y responder cuando aparezca el prompt.

## Errores comunes y puntos a tener en cuenta

- **No confundir el nombre de la variable**: es `MODO_APP`, no `MODO` ni `APP_MODE`; otra variable te dará `"produccion"`.
- **El argumento es posicional**: solo se lee `args[1]`; un nombre con espacios necesita comillas y los argumentos extra se ignoran.
- **Respuesta estricta**: solo `s`/`S` confirma; `si`, `sí` o `y` cancelan.
- **Sin stdin la ejecución se bloquea**: si no pasas entrada y no escribes nada, el programa espera indefinidamente.
- **La variable no es persistente**: `MODO_APP=debug cargo run ...` solo afecta a esa ejecución; para fijarla usa `export MODO_APP=debug`.
