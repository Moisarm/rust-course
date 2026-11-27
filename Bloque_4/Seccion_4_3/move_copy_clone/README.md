# Sección 4.3 — Move, Copy y Clone

## ¿De qué trata este paquete?

Cuando asignas un valor a otra variable o lo pasas a una función, Rust puede hacer tres cosas: **mover** la propiedad, **copiar** el valor o **clonarlo** explícitamente. Saber cuál ocurre evita errores del tipo "use of moved value" y también copias costosas innecesarias.

El programa usa enteros, `String` y un `struct Punto` para mostrar los tres comportamientos uno al lado del otro. Es un paquete corto, pero toca una de las decisiones más frecuentes al escribir Rust.

## Conceptos clave

- **Move (mover)**: se transfiere la propiedad; el original queda invalidado. Es lo que pasa con `String`, `Vec` y structs que contienen datos en el heap.
  ```rust
  let a = String::from("Rust");
  let b = a; // move: `a` ya no es usable
  ```
- **Copy (copiar)**: duplicación implícita y barata, solo para tipos cuyos bits se pueden copiar tal cual (`i32`, `bool`, `char`, arrays de tipos `Copy`...). El original sigue vivo.
  ```rust
  let a = 10;
  let b = a; // copia; `a` sigue disponible
  ```
- **Clone (clonar)**: duplicación **explícita** mediante `.clone()`. Puede reservar memoria nueva y copiar el contenido del heap, así que puede ser costosa.
  ```rust
  let a = String::from("Rust");
  let b = a.clone(); // dos String independientes
  ```
- **El trait `Copy` es una marca**: un tipo solo puede ser `Copy` si todos sus campos lo son; además no puede implementar `Drop`.
- **`#[derive(...)]`**: genera implementaciones automáticas. Aquí se usa `#[derive(Debug, Copy, Clone)]` para poder imprimir el struct y copiarlo.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` define el binario `move_copy_clone` con edición 2021; todo vive en `src/main.rs`.

Primero se declara un struct pequeño y copiable:

```rust
#[derive(Debug, Copy, Clone)]
struct Punto {
    x: i32,
    y: i32,
}
```

Como `i32` es `Copy`, el struct también puede serlo. Gracias a `Debug`, luego se imprime con `{punto_a:?}`.

Hay dos funciones que evidencian la diferencia al pasar argumentos:

```rust
fn imprimir_entero(valor: i32) { ... }   // recibe una copia
fn imprimir_texto(texto: String) { ... } // recibe ownership (move)
```

En `main` se recorre el tema en varios pasos:

1. `let b = a;` con `a = 10` es una **copia**; ambos se imprimen y `a` sigue usable incluso después de `imprimir_entero(a)`.
2. `let texto_movido = texto_original;` es un **move**: solo se imprime `texto_movido`, porque `texto_original` quedó invalidado.
3. `let texto_clonado = texto_base.clone();` crea un `String` independiente; se imprimen los dos.
4. `let punto_b = punto_a;` **copia** el struct gracias a `Copy`; ambos puntos se imprimen.
5. `imprimir_texto(texto_clonado)` consume el clon. No se vuelve a usar después, así que el move es correcto.
6. Se repiten los patrones con `variable_a_asignar` (copia de `i32`) y con `texto` (move de `String`), y se cierra con otro `.clone()` de un texto.

Al compilar verás un aviso: los campos `x` e `y` "nunca se leen". Es solo `dead_code`: el compilador ignora los usos dentro de implementaciones derivadas como `Debug`.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la **raíz del workspace** (`CursoRust/`).
2. Ejecuta el paquete usando el nombre exacto de `Cargo.toml`:

   ```bash
   cargo run -p move_copy_clone
   ```

3. Salida esperada (resumida; antes puede aparecer el `warning` de campos no leídos):

   ```text
   a sigue disponible: 10
   b contiene una copia: 10
   Entero recibido: 10
   a también sigue disponible después de la función: 10
   Texto movido: Rust
   Texto base: Ownership
   Texto clonado: Ownership
   Punto A: Punto { x: 3, y: 4 }
   Punto B: Punto { x: 3, y: 4 }
   Texto recibido: Ownership
   original: 10, copia: 10
   I don't think i've got something to say
   original: Este texto se va a clonar, clonado: Este texto se va a clonar
   ```

4. Para comprobar la compilación: `cargo check -p move_copy_clone`.

## Errores comunes y puntos a tener en cuenta

- **Usar el original tras un move**: `println!("{}", texto_original);` después de moverlo no compila.
- **Creer que `String` se copia al asignar**: no implementa `Copy`; se mueve. Usa `.clone()` si de verdad necesitas dos dueños.
- **Clonar por reflejo**: en tipos `Copy` (números, tuplas de números) `.clone()` es redundante e innecesario.
- **Ignorar el coste de `clone`**: duplica el heap; en bucles grandes puede ser un problema de rendimiento.
- **Derivar `Copy` con campos no copiables**: si el struct tuviera un `String`, `#[derive(Copy)]` no compilaría.
- **Confundir move con préstamo**: pasar `&texto` no mueve nada; pasar `texto` sí.
