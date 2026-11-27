# Sección 3.2 — String vs &str

## ¿De qué trata este paquete?

En Rust hay dos formas muy comunes de trabajar con texto: `&str`, que es una
*ventana prestada* a un texto que ya existe, y `String`, que es un texto propio
guardado en el heap y que puede crecer.

Este paquete muestra la diferencia en la práctica: crear textos, modificarlos,
pasarlos a funciones, contar sus bytes y sus caracteres, y tomar solo una parte.
Rust guarda el texto en **UTF-8**, así que un carácter puede ocupar varios bytes.

## Conceptos clave

**1. `&str`: préstamo de texto.** No es dueño de los datos; normalmente apunta a
un literal del binario o a una parte de un `String`.

```rust
let lenguaje: &str = "Rust";
```

**2. `String`: texto propio y modificable.** Vive en el heap y puede crecer con
`push` (un carácter) o `push_str` (varios caracteres).

```rust
let mut mensaje = String::from("Aprender");
mensaje.push(' ');
mensaje.push_str("Rust");
```

**3. UTF-8 y bytes.** `len()` devuelve el número de **bytes**, mientras que
`chars().count()` cuenta **caracteres Unicode**. `"México"` tiene 7 bytes y 6
caracteres.

**4. `String` se convierte en `&str` sin copiar.** Un `&String` se puede pasar
donde se espera `&str` gracias a la coerción de referencias; por eso las funciones
suelen pedir `&str`.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` es mínimo: nombre, versión y edición, sin dependencias externas.

```toml
[package]
name = "string_vs_str"
version = "0.1.0"
edition = "2021"
```

En `src/main.rs` hay dos funciones auxiliares. La primera recibe `&str`, así que
acepta tanto literales como referencias a un `String`:

```rust
fn imprimir_saludo(nombre: &str) {
    println!("Hola, {nombre}");
}
```

La segunda mide el texto de dos maneras distintas y lo explica por sí sola:

```rust
fn contar_bytes_y_caracteres(texto: &str) {
    println!("Texto: {texto}");
    println!("Bytes: {}", texto.len());
    println!("Caracteres Unicode: {}", texto.chars().count());
}
```

Dentro de `main` se empieza con un literal prestado. Luego se crea un `String`
mutable y se construye paso a paso: un espacio, la palabra `Rust` y una frase
extra. Aquí se ve por qué hace falta `mut`:

```rust
let lenguaje: &str = "Rust";
imprimir_saludo(lenguaje);

let mut mensaje = String::from("Aprender");
mensaje.push(' ');
mensaje.push_str("Rust");
mensaje.push_str(" es útil");
println!("Mensaje completo: {mensaje}");
```

Con `"México"` se demuestra el asunto UTF-8: la llamada imprime 7 bytes pero 6
caracteres. Después se toman las tres primeras letras con `chars().take(3)` y
`collect()`:

```rust
let primeras_letras: String = palabra.chars().take(3).collect();
```

Más abajo, `&mensaje` se guarda como `&str` y se pasa a la función de saludo: no
se copia el texto, solo se presta. Finalmente el programa vuelve a declarar
`lenguaje` y `mensaje` (shadowing) con valores nuevos, construye un segundo texto
desde cero con `String::new()` y lo imprime.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p string_vs_str
```

3. Salida esperada:

```text
Hola, Rust
Mensaje completo: Aprender Rust es útil
Texto: México
Bytes: 7
Caracteres Unicode: 6
Primeras tres letras: Méx
Hola, Aprender Rust es útil
Mensaje creado: Mensaje random Typescript
```

Puedes revisar advertencias de compilación con `cargo check -p string_vs_str`.

## Errores comunes y puntos a tener en cuenta

- **No indexes un `String` con `[0]`**: Rust no permite indexar por número porque
  un carácter puede ocupar varios bytes. Usa `chars().nth(0)` o un iterador.
- **Cortar en medio de un carácter hace *panic***. `&texto[0..2]` funciona solo si
  la posición 2 cae en un límite de carácter; con acentos es fácil fallar.
- **`len()` no es «cantidad de letras»**: cuenta bytes. Si te interesa el número
  de caracteres, usa `chars().count()`.
- **`&str` no se modifica**: para cambiar texto necesitas `String` y declararlo
  con `mut`; de lo contrario el compilador rechaza `push`/`push_str`.
