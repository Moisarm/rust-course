# Sección 4.5 — Slices y vistas prestadas de datos

## ¿De qué trata este paquete?

Un **slice** es una "ventana" a una parte de una colección: no copia los datos, solo guarda dónde empiezan y cuántos elementos abarcan. Es la herramienta ideal para leer un fragmento de un `String` o de un array sin duplicar memoria ni perder el ownership original.

El ejemplo obtiene la primera palabra de una frase, suma una porción de un array y recorta el inicio de un texto. Todo con préstamos: el dueño de los datos sigue siendo la variable original.

## Conceptos clave

- **Slice de string (`&str`)**: vista de una secuencia de bytes UTF-8. Se crea con rangos.
  ```rust
  let frase = String::from("Rust seguro");
  let primera = &frase[0..4]; // "Rust"
  ```
- **Slice de array (`&[T]`)**: vista de elementos contiguos de un array o `Vec`.
  ```rust
  let nums = [5, 10, 15, 20];
  let parte = &nums[1..3]; // [10, 15]
  ```
- **Rango con fin exclusivo**: `1..4` incluye los índices 1, 2 y 3, no el 4.
- **Los slices son préstamos**: mientras exista un slice inmutable, el dueño no puede modificarse; el slice no libera ni posee los datos.
- **Un slice es un "puntero gordo"**: internamente guarda la dirección de inicio y la longitud, por eso conoce sus límites.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` define el binario `slices_vistas` (edición 2021). Todo el código está en `src/main.rs`.

La primera función busca un espacio recorriendo los bytes y devuelve un `&str` que apunta al inicio del texto recibido:

```rust
fn primera_palabra(texto: &str) -> &str {
    for (indice, byte) in texto.bytes().enumerate() {
        if byte == b' ' {
            return &texto[..indice];
        }
    }
    texto
}
```

- `bytes()` recorre byte a byte y `enumerate()` añade el índice.
- `b' '` es el byte del espacio (ASCII).
- `&texto[..indice]` es un rango desde 0 hasta el espacio, con fin exclusivo.
- Si no hay espacio, se devuelve el texto completo.
- El `&str` retornado sigue prestando datos de `texto`; no se crea un `String` nuevo.

La segunda función suma un slice de enteros:

```rust
fn sumar_slice(numeros: &[i32]) -> i32 {
    let mut suma = 0;
    for numero in numeros {
        suma += numero;
    }
    suma
}
```

Recibe `&[i32]`, así que funciona con arrays, vectores o cualquier parte de ellos, y nunca toma ownership.

En `main` se crea `frase = "Rust seguro y rápido"` y `primera_palabra(&frase)` devuelve `"Rust"`. Luego se crea `numeros = [5, 10, 15, 20, 25]` y `&numeros[1..4]` produce `[10, 15, 20]`, cuya suma es `45`. Finalmente `&frase[..4]` vuelve a mostrar `"Rust"`.

Fíjate en que `frase` se sigue imprimiendo completa después de crear los slices: prestar no la invalida.

## Cómo ejecutarlo paso a paso

1. Sitúate en la **raíz del workspace** (`CursoRust/`).
2. Ejecuta el paquete con el nombre de `Cargo.toml`:

   ```bash
   cargo run -p slices_vistas
   ```

3. Salida esperada:

   ```text
   Frase completa: Rust seguro y rápido
   Primera palabra: Rust
   Slice de números: [10, 15, 20]
   Suma del slice: 45
   Slice inicial de la frase: Rust
   ```

4. Para comprobar la compilación: `cargo check -p slices_vistas`.

## Errores comunes y puntos a tener en cuenta

- **Cortar dentro de un carácter UTF-8**: `&"rápido"[..2]` puede entrar en pánico si el índice cae a mitad de un carácter; los rangos de `str` son índices de **bytes**.
- **Salirse del rango**: `&numeros[0..10]` con cinco elementos provoca un pánico en ejecución.
- **Confundir longitud con índice final**: `1..4` toma tres elementos; el límite superior no se incluye.
- **Intentar modificar a través de un slice inmutable**: un `&[T]` o `&str` solo permite lectura; para escribir necesitas `&mut [T]`.
- **Devolver un slice de un dato local**: si el `String` se crea dentro de la función, el `&str` devuelto quedaría colgando; el préstamo debe venir de fuera.
- **Creer que el slice copia**: no reserva memoria nueva para los elementos, solo apunta a los existentes.
