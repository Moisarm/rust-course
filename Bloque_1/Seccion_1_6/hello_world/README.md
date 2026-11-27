# Sección 1.6 — Primer programa: Hello, world!

## ¿De qué trata este paquete?

Es el "Hola, mundo" de Rust. Un programa mínimo que imprime dos mensajes en la terminal y sirve para entender la **estructura más pequeña posible** de un ejecutable: un archivo `main.rs` con una función `main`.

Además, este paquete invita a comparar los tres comandos básicos de Cargo: `check`, `build` y `run`.

## Conceptos clave

### La función `main`

Todo binario de Rust empieza en `main`. No importa el nombre del archivo ni la cantidad de funciones que tengas: el programa siempre arranca allí.

```rust
fn main() {
    // aquí empieza el programa
}
```

- `fn` declara una función.
- `main` es el nombre especial que busca el sistema operativo.
- Los paréntesis vacíos indican que no recibe argumentos.
- Las llaves `{}` delimitan el cuerpo.

### `println!` y las macros

`println!` no es una función normal: es una **macro**. Se reconoce por el `!`. Las macros pueden hacer cosas que una función no puede, como revisar el formato del texto en tiempo de compilación.

```rust
println!("Hello, world!");
```

El texto entre comillas es un *string literal* (`&str`). `println!` lo imprime y agrega un salto de línea.

### Compilar vs. ejecutar

Rust es un lenguaje **compilado**: antes de correr el programa, el código debe traducirse a un binario.

```text
main.rs  →  cargo check  →  cargo build  →  cargo run
             (revisa)        (compila)       (compila + ejecuta)
```

- `cargo check`: detecta errores de tipos y préstamos sin generar el ejecutable. Es el más rápido para iterar.
- `cargo build`: genera el binario en `target/debug/`.
- `cargo run`: hace lo mismo que `build` si es necesario y luego ejecuta.

### Comentarios

El archivo tiene un bloque `/* ... */` al inicio. Es un comentario de varias líneas: el compilador lo ignora. Sirve como apunte de estudio, no afecta al programa.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

```toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2021"
```

Define el nombre (`hello_world`), la versión y la edición del lenguaje. No hay dependencias.

### `src/main.rs`

```rust
fn main() {
    println!("Hello, world!");
    println!("Mi primer programa en Rust compiló correctamente.");
}
```

Paso a paso:

1. `fn main()` abre el punto de entrada.
2. La primera macro imprime el saludo clásico.
3. La segunda macro imprime un mensaje que confirma que el binario se compiló y ejecutó.
4. Al llegar al final de `main`, el programa termina con código de salida `0` (éxito).

Debajo de `main` hay un comentario con un **ejercicio autónomo**: cambiar el saludo, agregar una tercera línea, ejecutar `cargo check` antes de `cargo run` y observar si el compilador detecta errores. No es código ejecutable; es una propuesta de práctica.

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace**:

1. Revisa el código:

   ```bash
   cargo check -p hello_world
   ```

   Salida esperada:

   ```text
   Checking hello_world v0.1.0 (...)
   Finished `dev` profile [unoptimized + debuginfo] target(s)
   ```

2. Compila:

   ```bash
   cargo build -p hello_world
   ```

3. Ejecuta:

   ```bash
   cargo run -p hello_world
   ```

   Salida esperada:

   ```text
   Hello, world!
   Mi primer programa en Rust compiló correctamente.
   ```

4. (Opcional) Ejecuta el binario directamente:

   ```bash
   ./target/debug/hello_world
   ```

## Errores comunes y puntos a tener en cuenta

- **Escribir `println` sin `!`**: `println` a secas no existe como función; la macro necesita el signo de exclamación.
- **Olvidar las llaves de `main`**: el compilador marcará un error de sintaxis.
- **Usar comillas simples para texto**: `'Hello'` es un `char` (un solo carácter) y fallará; para cadenas usa comillas dobles.
- **Buscar el ejecutable en `src/`**: los binarios se generan en `target/debug/`.
- **Pensar que `cargo check` ejecuta el programa**: no lo hace, solo verifica que compile.
- **Modificar y no volver a compilar**: `cargo run` recompila automáticamente si detecta cambios.
