# Sección 4.4 — Borrowing y referencias

## ¿De qué trata este paquete?

**Borrowing** (préstamo) es la forma que tiene Rust de dejar que una función use un valor **sin** quitarle la propiedad a su dueño. En lugar de mover el dato, se presta mediante una referencia: `&T` para leer y `&mut T` para modificar.

El ejemplo demuestra la regla más importante del tema: puedes tener muchas referencias inmutables **o** una sola mutable, pero nunca ambas a la vez sobre el mismo valor. Los bloques del código están puestos a propósito para que los préstamos terminen antes de pedir el siguiente.

## Conceptos clave

- **Referencia inmutable (`&T`)**: permite leer el valor sin tomar ownership. Se pueden tener varias simultáneamente.
  ```rust
  let s = String::from("Rust");
  let r1 = &s;
  let r2 = &s; // válido: varios lectores
  ```
- **Referencia mutable (`&mut T`)**: permite modificar el valor prestado. Solo puede existir una y el dueño no puede usarse mientras esté activa.
  ```rust
  let mut s = String::from("Rust");
  let r = &mut s;
  r.push_str("!");
  ```
- **Aliasing XOR mutabilidad**: o muchos lectores, o un escritor; nunca los dos a la vez. Esto elimina carreras de datos en tiempo de compilación.
- **Non-Lexical Lifetimes (NLL)**: el préstamo termina en su último uso, no necesariamente al cerrar la llave. Aun así, aquí se usan bloques explícitos para que la intención sea visible.
- **Coerción de `&String` a `&str`**: una `&String` puede usarse donde se espera `&str`; por eso las funciones suelen aceptar `&str` para ser más flexibles.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el binario `borrowing_referencias` (edición 2021) y el código está en `src/main.rs`.

Hay tres funciones pequeñas, cada una con una forma distinta de préstamo:

```rust
fn calcular_longitud(texto: &String) -> usize {
    texto.len()
}

fn agregar_sufijo(texto: &mut String, sufijo: &str) {
    texto.push_str(sufijo);
}

fn imprimir_referencia(etiqueta: &str, texto: &String) {
    println!("{etiqueta}: {texto}");
}
```

`calcular_longitud` e `imprimir_referencia` solo leen: reciben `&String` y no podrían modificar el contenido. `agregar_sufijo` recibe `&mut String`, así que sí puede llamar a `push_str`.

En `main` se crea `let mut mensaje = String::from("Aprender Rust");`. La palabra `mut` es necesaria porque más adelante se pedirá un préstamo mutable.

El primer bloque crea dos referencias inmutables al mismo `mensaje`:

```rust
let referencia_1 = &mensaje;
let referencia_2 = &mensaje;
```

Ambas se usan para imprimir y para calcular la longitud (`13` bytes). Al cerrar el bloque, esos préstamos mueren.

El segundo bloque pide una referencia mutable y la pasa a la función:

```rust
let referencia_mutable = &mut mensaje;
agregar_sufijo(referencia_mutable, " mejora el diseño de software");
```

El texto se modifica en el mismo `String` original, sin copiarlo. Cuando el bloque termina, el préstamo mutable se libera y `main` puede volver a leer `mensaje` en el `println!` final.

Si los dos bloques se solaparan (por ejemplo, usando `referencia_1` después de crear `referencia_mutable`), el compilador rechazaría el programa. Esa es exactamente la garantía que se quiere mostrar.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la **raíz del workspace** (`CursoRust/`).
2. Ejecuta el paquete por su nombre de `Cargo.toml`:

   ```bash
   cargo run -p borrowing_referencias
   ```

3. Salida esperada:

   ```text
   Referencia 1: Aprender Rust
   Referencia 2: Aprender Rust
   Longitud: 13
   Mensaje final: Aprender Rust mejora el diseño de software
   ```

4. Para verificar sin ejecutar: `cargo check -p borrowing_referencias`.

## Errores comunes y puntos a tener en cuenta

- **Mezclar `&` y `&mut` a la vez**: `let r1 = &x; let r2 = &mut x;` falla mientras `r1` se use después.
- **Olvidar `mut` en el dueño**: para crear `&mut valor`, la variable original debe declararse `mut`.
- **Creer que la referencia copia**: prestar no duplica el `String`; solo se pasa una dirección.
- **Devolver una referencia a un local**: si la función crea el `String` y devuelve `&String`, el dato muere al salir; devuelve el `String` o recibe una referencia.
- **Usar el dueño durante un préstamo mutable**: mientras `referencia_mutable` esté viva, no puedes leer ni escribir `mensaje` por otra vía.
- **Elegir `&String` cuando basta `&str`**: aceptar `&str` hace la función más general y evita dependencias innecesarias del tipo concreto.
