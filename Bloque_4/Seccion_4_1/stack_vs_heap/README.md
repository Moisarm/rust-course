# Sección 4.1 — Stack vs Heap

## ¿De qué trata este paquete?

Cuando un programa crea datos, Rust decide dónde guardarlos: en el **stack** (una pila ordenada y muy rápida) o en el **heap** (una zona más flexible, pero que exige pedir memoria). Entender esta diferencia es la base para comprender por qué unas variables se copian solas, por qué otras se "mueven" y por qué un `String` puede crecer mientras un array no.

Este ejemplo compara ambos mundos con enteros, arrays y `String`, e incluye dos pares de funciones casi idénticas para que veas que el tipo de dato cambia el comportamiento, no la lógica.

## Conceptos clave

- **Stack (pila)**: guarda valores de tamaño conocido al compilar y se libera en orden LIFO. Es rapidísimo porque solo mueve un puntero de pila.
  ```rust
  let x: i32 = 42;          // 4 bytes en el stack
  let a: [i32; 3] = [1, 2, 3]; // tamaño fijo, también en el stack
  ```
- **Heap (montículo)**: guarda datos cuyo tamaño puede cambiar o no se conoce al compilar. Se pide memoria al *allocator* y se accede mediante un puntero.
  ```rust
  let s = String::from("Rust"); // el texto vive en el heap
  ```
- **El `String` es un híbrido**: en el stack vive su "cabecera" (puntero, longitud y capacidad); en el heap viven los bytes del texto.
- **Ownership y liberación automática**: cuando el dueño de un dato del heap sale de scope, Rust llama a `drop` y libera esa memoria. No hay `free` manual.
- **Capacidad vs longitud**: `len()` son los bytes usados y `capacity()` los bytes reservados. La capacidad puede ser mayor que la longitud porque el `String` reserva espacio extra para crecer.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara un binario simple llamado `stack_vs_heap` (edición 2021); todo el código está en `src/main.rs`.

Primero hay dos funciones que reciben datos "de stack" **por valor**:

```rust
fn imprimir_info_stack(numero: i32, arreglo: [i32; 3]) {
    println!("Número recibido: {numero}");
    println!("Arreglo recibido: {arreglo:?}");
}
```

Como `i32` y `[i32; 3]` son tipos `Copy`, la función recibe copias. Por eso, tras llamarla, `main` sigue pudiendo imprimir `numero` y `arreglo` sin problemas (se ve en las líneas 56-57).

Para el texto se usa una **referencia** y así evitar mover el `String`:

```rust
fn imprimir_info_heap(texto: &String) {
    println!("Texto recibido: {texto}");
    println!("Longitud en bytes: {}", texto.len());
    println!("Capacidad actual: {}", texto.capacity());
}
```

En `main` se crea `mensaje` con `String::from("Rust")` y se amplía con `push_str`; eso demuestra que el `String` puede crecer. Luego se pasa `&mensaje`, de modo que la función solo observa y `mensaje` sigue siendo el dueño.

Después el programa repite el patrón con otros nombres (`imprimir_info_de_stack` con `[i32; 4]` e `imprimir_info_de_string`), cambia el texto con otro `push_str` y vuelve a imprimir longitud y capacidad. Las dos parejas de funciones hacen lo mismo: la única diferencia didáctica es que una trabaja con datos copiables y la otra con datos que administran heap.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la **raíz del workspace** (`CursoRust/`).
2. Compila y ejecuta el paquete por su nombre de `Cargo.toml`:

   ```bash
   cargo run -p stack_vs_heap
   ```

3. Salida esperada (resumida):

   ```text
   Número recibido: 42
   Arreglo recibido: [10, 20, 30]
   Texto recibido: Rust maneja memoria con ownership
   Longitud en bytes: 33
   Capacidad actual: 33
   Número después de la función: 42
   Arreglo después de la función: [10, 20, 30]
   Mensaje después de la función: Rust maneja memoria con ownership
   Variable entera: 100
   Array: [1, 2, 3, 4]
   Una frase cualquiera Modificada apartir de aquí
   Longitud: 48
   Capacidad: 48
   ```

   Las capacidades concretas pueden variar entre versiones de Rust; lo importante es que `capacity() >= len()`.

4. Si solo quieres verificar que compila: `cargo check -p stack_vs_heap`.

## Errores comunes y puntos a tener en cuenta

- **Creer que el `String` completo vive en el heap**: solo sus bytes; la estructura con puntero, longitud y capacidad está en el stack.
- **Confundir `len` con `capacity`**: `len` es lo ocupado, `capacity` lo reservado. No siempre coinciden.
- **Pensar que un array puede crecer**: `[i32; 3]` tiene tamaño fijo en compilación; para tamaño dinámico usa `Vec<T>`.
- **Mover un `String` sin querer**: pasar `String` por valor a una función lo mueve; usa `&String` o `&str` si solo necesitas leerlo.
- **Asumir un orden de liberación distinto al LIFO**: los valores locales se destruyen en orden inverso a su declaración.
