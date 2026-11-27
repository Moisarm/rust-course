# Sección 9.3 — Lectura y escritura de archivos

## ¿De qué trata este paquete?

Guardar información entre ejecuciones es una necesidad básica: reportes, listas de tareas, registros. Este paquete escribe un texto en un archivo, lo vuelve a leer, cuenta sus líneas y, además, intenta leer un archivo inexistente para mostrar cómo se ve un error real.

Todo se hace con `std::fs`, la biblioteca estándar: no hay dependencias externas ni base de datos. Es el punto de partida para entender por qué las operaciones de disco devuelven `Result` en lugar de fallar en silencio.

## Conceptos clave

**1. `fs::write` crea o reemplaza un archivo.** Si ya existía, su contenido anterior se pierde por completo: `fs::write("notas.txt", "texto")?;`

**2. `fs::read_to_string` lee todo el contenido.** Carga el archivo entero en memoria y solo funciona si es UTF-8 válido: `fs::read_to_string("notas.txt")?;`

**3. `Path` representa rutas de forma portable.** En lugar de cadenas sueltas, se pasa una referencia a `Path`.

```rust
use std::path::Path;
let ruta = Path::new("reporte_cli.txt");
```

**4. Los errores de disco son recuperables.** Archivo inexistente, permisos, disco lleno… todo llega como `io::Error` dentro de un `Result`, y el programa decide si lo propaga o lo maneja.

**5. Contar líneas con `lines()`.** Separa por saltos de línea y no cuenta una línea vacía extra al final: `"a\nb\nc".lines().count()` da `3`.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` define el paquete `archivos` (edición 2021, sin dependencias). La lógica completa está en `src/main.rs`, con tres importaciones:

```rust
use std::fs;
use std::io;
use std::path::Path;
```

Hay tres funciones pequeñas, cada una con una responsabilidad:

```rust
fn guardar_reporte(ruta: &Path, contenido: &str) -> io::Result<()> {
    fs::write(ruta, contenido)
}

fn leer_reporte(ruta: &Path) -> io::Result<String> {
    fs::read_to_string(ruta)
}

fn contar_lineas(contenido: &str) -> usize {
    contenido.lines().count()
}
```

- `guardar_reporte` devuelve el `Result` de `fs::write` sin envolverlo: el error sube tal cual.
- `leer_reporte` hace lo mismo con `fs::read_to_string`.
- `contar_lineas` no puede fallar, por eso devuelve `usize` directamente.

`main` usa la ruta relativa `reporte_cli.txt`, escribe un contenido de tres líneas y lo recupera del disco:

```rust
fn main() -> io::Result<()> {
    let ruta = Path::new("reporte_cli.txt");

    let contenido = "Reporte de ejemplo\nRust puede leer y escribir archivos\nFin del reporte";
    guardar_reporte(ruta, contenido)?;

    let texto = leer_reporte(ruta)?;
    let total_lineas = contar_lineas(&texto);

    println!("Contenido del archivo:");
    println!("{texto}");
    println!("Total de líneas: {total_lineas}");
```

El `?` corta la ejecución si falla la escritura o la lectura. Después se provoca a propósito un error controlado:

```rust
    match leer_reporte(Path::new("archivo_inexistente.txt")) {
        Ok(texto) => println!("Archivo inesperadamente encontrado: {texto}"),
        Err(error) => eprintln!("No se pudo leer archivo_inexistente.txt: {error}"),
    }

    Ok(())
}
```

Aquí no se usa `?`: con `match` el error se muestra como advertencia y el programa termina con éxito. La rama `Ok` es defensiva, por si alguien crea ese archivo antes de ejecutar. El bloque final de comentarios propone `guardar_lista` y `leer_lista` para practicar slices y `join("\n")`.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`. Es importante ejecutar ahí porque `reporte_cli.txt` es relativa al directorio actual: el archivo se crea en la raíz del workspace.

1. Ejecuta el paquete:

```bash
cargo run -p archivos
```

2. Salida esperada:

```text
Contenido del archivo:
Reporte de ejemplo
Rust puede leer y escribir archivos
Fin del reporte
Total de líneas: 3
No se pudo leer archivo_inexistente.txt: No such file or directory (os error 2)
```

El último mensaje va a stderr; el texto exacto puede variar según la plataforma.

3. Comprueba el archivo generado y vuelve a ejecutar (no falla, porque `fs::write` sobrescribe):

```bash
cat reporte_cli.txt
cargo run -p archivos
```

```text
Reporte de ejemplo
Rust puede leer y escribir archivos
Fin del reporte
```

## Errores comunes y puntos a tener en cuenta

- **`fs::write` borra lo anterior**: no agrega al final; para eso haría falta `OpenOptions` en modo append.
- **Rutas relativas y directorio actual**: si ejecutas el binario desde otra carpeta, buscará o creará `reporte_cli.txt` allí.
- **`archivo_inexistente.txt` no se crea**: el programa solo lo lee; si lo creas tú, verás la rama `Ok`.
- **Sin salto de línea final**: se escribió exactamente el contenido literal, por eso `lines()` cuenta 3 y no 4.
- **UTF-8 obligatorio**: `read_to_string` falla con archivos binarios o con otra codificación.
- **No se crean directorios**: una ruta con una carpeta inexistente devolvería error.
