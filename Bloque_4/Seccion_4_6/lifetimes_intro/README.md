# Sección 4.6 — Introducción a lifetimes

## ¿De qué trata este paquete?

Los **lifetimes** (tiempos de vida) son anotaciones que le dicen al compilador durante cuánto tiempo una referencia es válida y cómo se relacionan las referencias de una función. No alargan la vida de nada: solo describen y verifican que nunca uses un dato ya liberado.

El ejemplo compara dos `&str` y devuelve el más largo, además de crear un struct que guarda una referencia a un fragmento de texto. Con eso se ven las dos situaciones donde las anotaciones suelen aparecer por primera vez: funciones que devuelven préstamos y structs con referencias.

## Conceptos clave

- **Un lifetime es un nombre para un préstamo**: por convención `'a`, aunque puede ser cualquier identificador.
  ```rust
  fn devolver<'a>(texto: &'a str) -> &'a str { texto }
  ```
- **Relación, no extensión**: `'a` no hace que el dato viva más; obliga a que la salida no viva más que las entradas.
- **Elisión de lifetimes**: en casos simples Rust los infiere y no hay que escribirlos. En `fn primera(texto: &str) -> &str` el retorno hereda el lifetime de la entrada.
- **Structs con referencias**: si un struct guarda un `&str`, necesita un parámetro de lifetime; el struct no puede vivir más que el texto prestado.
  ```rust
  struct Fragmento<'a> { texto: &'a str }
  ```
- **`'static`**: lifetime especial para datos que viven todo el programa, como los literales de string; no es la solución para cualquier error de préstamo.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el binario `lifetimes_intro` (edición 2021). Todo está en `src/main.rs`.

Primero se define un struct que presta un fragmento de texto:

```rust
struct Fragmento<'a> {
    texto: &'a str,
}
```

El parámetro `'a` indica que `Fragmento` no es dueño del texto: solo lo referencia. Si el `String` original desaparece, el struct no puede seguir usándose.

La función principal del ejemplo compara longitudes y devuelve una de las dos referencias:

```rust
fn texto_mas_largo<'a>(primero: &'a str, segundo: &'a str) -> &'a str {
    if primero.len() >= segundo.len() {
        primero
    } else {
        segundo
    }
}
```

Aquí la anotación es obligatoria: hay dos referencias de entrada y el compilador no sabría a cuál atar la salida. Al usar el mismo `'a` en ambas y en el retorno, se declara que el resultado es válido mientras lo sean los dos argumentos. La función no copia ni crea texto: devuelve un préstamo.

Después se construye un `Fragmento` a partir de la primera oración:

```rust
fn crear_fragmento<'a>(texto: &'a str) -> Fragmento<'a> {
    let primera_oracion = texto.split('.').next().unwrap_or(texto);
    Fragmento { texto: primera_oracion }
}
```

`split('.')` separa por puntos, `next()` toma la primera parte y `unwrap_or(texto)` cubre el caso sin punto. El `Fragmento` resultante apunta dentro del `texto` recibido, por eso su lifetime debe coincidir con `'a`.

En `main` se crea `descripcion` (un `String`) y `alternativa` (un literal `&'static str`). `descripcion.as_str()` obtiene un `&str` prestado. `texto_mas_largo` devuelve el texto de `descripcion` porque es más largo. Luego `crear_fragmento` devuelve `"Rust evita referencias inválidas"`, la primera oración. Ambos resultados son válidos porque `descripcion` sigue viva hasta el final de `main`.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la **raíz del workspace** (`CursoRust/`).
2. Ejecuta el paquete por el nombre exacto de `Cargo.toml`:

   ```bash
   cargo run -p lifetimes_intro
   ```

3. Salida esperada:

   ```text
   Texto más largo: Rust evita referencias inválidas. También ayuda a diseñar APIs seguras.
   Primer fragmento: Rust evita referencias inválidas
   ```

4. Para verificar sin ejecutar: `cargo check -p lifetimes_intro`.

## Errores comunes y puntos a tener en cuenta

- **Devolver una referencia a un local**: `fn f() -> &str { let s = String::from("x"); &s }` no compila; `s` muere al salir.
- **Olvidar la anotación con varias entradas**: si hay dos `&str` y un retorno `&str`, Rust exige indicar cuál se está prestando.
- **Creer que `'a` alarga la vida**: solo documenta y verifica relaciones; la memoria se libera igual.
- **Hacer que un struct sobreviva a su texto**: un `Fragmento<'a>` no puede usarse después de que el `String` prestado se destruya.
- **Abusar de `'static`**: sirve para literales y datos globales, no para "arreglar" un préstamo local.
- **Confundir `String` con `&str`**: el `String` es dueño; el `&str` es una vista que necesita un lifetime válido.
