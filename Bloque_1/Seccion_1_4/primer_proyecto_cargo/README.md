# Sección 1.4 — Primer proyecto con Cargo

## ¿De qué trata este paquete?

Este es el primer proyecto del curso creado con **Cargo**, la herramienta oficial de Rust. El programa no hace cálculos complicados: solamente imprime dos mensajes para confirmar que el proyecto se creó bien y que Cargo puede revisarlo, compilarlo y ejecutarlo.

Piensa en Cargo como el "asistente de obra" de tu proyecto: organiza archivos, descarga dependencias y se encarga de llamar al compilador por ti.

## Conceptos clave

### ¿Qué es Cargo?

Cargo es el gestor de proyectos y de dependencias de Rust. Cuando ejecutas `cargo new`, genera automáticamente la estructura mínima:

```text
primer_proyecto_cargo/
├── Cargo.toml
└── src/
    └── main.rs
```

### El archivo `Cargo.toml`

Es el **manifiesto** del paquete. Aquí se declara el nombre, la versión y la edición de Rust:

```toml
[package]
name = "primer_proyecto_cargo"
version = "0.1.0"
edition = "2021"
```

- `name`: nombre del paquete. Debe coincidir con el que usas en `-p`.
- `version`: versión del proyecto (útil cuando se publica en crates.io).
- `edition`: versión del lenguaje/edición de Rust que usa el código.

### `cargo check`, `cargo build` y `cargo run`

| Comando | ¿Qué hace? | ¿Genera un ejecutable? |
| --- | --- | --- |
| `cargo check` | Revisa que el código compile, sin producir el binario final. Es el más rápido. | No |
| `cargo build` | Compila el proyecto y deja el binario en `target/debug/`. | Sí |
| `cargo run` | Compila (si hace falta) y ejecuta el programa. | Sí |

Una forma fácil de recordarlo: **check revisa, build construye, run ejecuta**.

### El workspace

Este paquete forma parte de un *workspace*: un conjunto de paquetes que comparten un mismo `Cargo.toml` en la raíz y una carpeta `target/`. Por eso se puede ejecutar desde la raíz con `-p nombre_del_paquete` en lugar de entrar a la carpeta.

## ¿Cómo funciona el código de este paquete?

### `src/main.rs`

Todo programa ejecutable de Rust necesita una función `main`. Es el punto de entrada: lo primero que corre cuando lanzas el binario.

```rust
fn main() {
    println!("Proyecto creado con Cargo.");
    println!("Cargo puede revisar, compilar y ejecutar proyectos de Rust.");
}
```

Paso a paso:

1. `fn main()` declara la función principal. No recibe parámetros ni devuelve nada.
2. `println!` es una **macro** (por el signo `!`) que imprime texto en la terminal y agrega un salto de línea.
3. Cada instrucción termina en `;`, salvo las expresiones que se usan como valor de retorno.
4. El texto entre comillas dobles es un `&str`, una cadena de texto fija.

### `Cargo.toml`

Solamente declara la identidad del paquete. No tiene dependencias externas, por eso el código puede ejecutarse sin descargar nada.

### `../seccion_1_4_comandos.sh`

Es un archivo de apoyo con los comandos que se usaron en la clase (`cargo new`, `cargo check`, `cargo build`, `cargo run`). No es código Rust ni se ejecuta como parte del paquete; sirve como chuleta de referencia.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la **raíz del workspace** (`CursoRust/`, donde está el `Cargo.toml` principal).

2. Revisa que el código no tenga errores:

   ```bash
   cargo check -p primer_proyecto_cargo
   ```

   Salida esperada (puede variar el tiempo):

   ```text
   Checking primer_proyecto_cargo v0.1.0 (...)
   Finished `dev` profile [unoptimized + debuginfo] target(s)
   ```

3. Compila el proyecto:

   ```bash
   cargo build -p primer_proyecto_cargo
   ```

4. Ejecuta el programa:

   ```bash
   cargo run -p primer_proyecto_cargo
   ```

   Salida esperada:

   ```text
   Proyecto creado con Cargo.
   Cargo puede revisar, compilar y ejecutar proyectos de Rust.
   ```

También puedes entrar a la carpeta del paquete y ejecutar `cargo run` sin `-p`:

```bash
cd Bloque_1/Seccion_1_4/primer_proyecto_cargo
cargo run
```

## Errores comunes y puntos a tener en cuenta

- **`error: package ID specification '...' did not match`**: revisa que el nombre en `-p` sea exactamente el de `name` en `Cargo.toml` (no el nombre de la carpeta).
- **Ejecutar desde otra carpeta**: si usas `-p`, debes estar dentro del workspace (en la raíz o en cualquier subcarpeta). Si estás fuera, Cargo no encuentra el `Cargo.toml`.
- **Confundir `cargo check` con `cargo run`**: `check` no ejecuta nada; solamente valida el código.
- **Olvidar el `;`**: en Rust casi todas las sentencias lo necesitan. La última expresión de una función o bloque puede omitirlo porque se convierte en el valor de retorno.
- **El binario no está en la carpeta del proyecto**: Cargo guarda los resultados en `target/debug/`, no junto a `src/`.
