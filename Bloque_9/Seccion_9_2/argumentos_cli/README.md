# Sección 9.2 — Argumentos de línea de comandos

## ¿De qué trata este paquete?

Una herramienta de terminal recibe instrucciones como palabras separadas: `buscar rust notas.txt`. Este paquete lee esos argumentos con `std::env::args`, los valida y los transforma en un enum `Comando` que el resto del programa maneja sin ambigüedad.

El objetivo es doble: entender que `args[0]` es el ejecutable (no un dato de negocio) y aprender a convertir una lista de textos en datos tipados, devolviendo un error claro cuando la entrada no tiene la forma esperada.

## Conceptos clave

**1. `env::args()` entrega los argumentos como `String`.** El primero es la ruta del binario; los datos empiezan en el índice 1: `let args: Vec<String> = std::env::args().collect();`

**2. Tras `cargo run`, los argumentos van después de `--`.** Ese separador indica a Cargo que lo siguiente es para tu programa: `cargo run -p argumentos_cli -- buscar rust notas.txt`.

**3. Parsear es convertir texto en una estructura válida.** Se centraliza la validación en una función que devuelve `Result`, en lugar de repartir `if` por todo el código.

**4. Un enum modela las acciones posibles.** Cada variante lleva solo los datos que necesita.

```rust
enum Comando {
    Buscar { consulta: String, ruta: String },
    Ayuda,
}
```

**5. Errores accionables.** El mensaje no solo dice “mal”: también muestra el uso correcto para que el usuario corrija la invocación.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` define el paquete `argumentos_cli` (edición 2021, sin dependencias). Toda la lógica está en `src/main.rs`, que importa `std::env` y usa el enum `Comando` de arriba (`Buscar` con consulta y ruta, o `Ayuda`).

`parsear_argumentos` recibe el slice completo (incluido el binario en la posición 0). Sin argumentos no hay error: se muestra la ayuda.

```rust
fn parsear_argumentos(args: &[String]) -> Result<Comando, String> {
    if args.len() < 2 {
        return Ok(Comando::Ayuda);
    }

    match args[1].as_str() {
        "buscar" => {
            if args.len() != 4 {
                Err(String::from("Uso esperado: buscar <consulta> <ruta>"))
            } else {
                Ok(Comando::Buscar {
                    consulta: args[2].clone(),
                    ruta: args[3].clone(),
                })
            }
        }
        "ayuda" | "--help" | "-h" => Ok(Comando::Ayuda),
        otro => Err(format!("Comando desconocido: {otro}")),
    }
}
```

- `buscar` exige exactamente dos datos extra: consulta y ruta.
- Se compara `len() != 4` porque se cuentan binario + subcomando + 2 parámetros.
- `clone()` obtiene `String` propias a partir del slice.
- `ayuda`, `--help` y `-h` son equivalentes; cualquier otra palabra produce error.

`imprimir_ayuda` documenta la interfaz, y `main` recolecta los argumentos y hace `match` sobre el resultado:

```rust
fn main() {
    let args: Vec<String> = env::args().collect();

    match parsear_argumentos(&args) {
        Ok(Comando::Buscar { consulta, ruta }) => {
            println!("Buscando '{consulta}' en el archivo '{ruta}'.");
        }
        Ok(Comando::Ayuda) => imprimir_ayuda(),
        Err(error) => {
            eprintln!("Error: {error}");
            imprimir_ayuda();
        }
    }
}
```

El error va a stderr y la ayuda a stdout, así el fallo se distingue de la salida normal. Este programa **no lee ni escribe archivos**: solo anuncia qué buscaría.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`.

1. Caso normal:

```bash
cargo run -p argumentos_cli -- buscar rust notas.txt
```

```text
Buscando 'rust' en el archivo 'notas.txt'.
```

2. Ver la ayuda (también con `--help`, `-h` o sin argumentos):

```bash
cargo run -p argumentos_cli -- ayuda
```

```text
Uso:
  argumentos_cli buscar <consulta> <ruta>
  argumentos_cli ayuda
```

3. Faltan parámetros de `buscar`:

```bash
cargo run -p argumentos_cli -- buscar rust
```

```text
Error: Uso esperado: buscar <consulta> <ruta>
Uso:
  argumentos_cli buscar <consulta> <ruta>
  argumentos_cli ayuda
```

4. Un comando desconocido, como `cargo run -p argumentos_cli -- borrar todo`, imprime `Error: Comando desconocido: borrar` seguido de la ayuda.

## Errores comunes y puntos a tener en cuenta

- **Olvidar el `--`**: sin él, Cargo interpreta `buscar`, `rust`, etc. y falla antes de ejecutar tu binario.
- **Contar mal los índices**: `args[0]` es el ejecutable; por eso `buscar` con dos datos ocupa cuatro posiciones.
- **Usar `args[1]` sin comprobar la longitud**: la guarda `args.len() < 2` lo evita; sin ella, el acceso fuera de rango provoca un panic.
- **Comillas para textos con espacios**: `-- buscar "hola mundo" notas.txt` mantiene la consulta como un solo argumento.
- **Longitud estricta**: `buscar rust notas.txt extra` también devuelve el mensaje de uso, porque se exige `len() == 4`.
