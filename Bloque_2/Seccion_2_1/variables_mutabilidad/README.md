# Sección 2.1 — Variables, mutabilidad y shadowing

## ¿De qué trata este paquete?

En Rust una variable es una caja con nombre donde guardas un valor. Lo distinto de otros lenguajes es que, por defecto, esa caja está **cerrada**: nadie puede cambiar lo que hay dentro salvo que tú lo pidas explícitamente con `mut`.

Este paquete recorre las tres formas básicas de guardar datos: variables inmutables, variables mutables, constantes, y además el *shadowing*, que permite reutilizar un nombre creando una variable nueva en lugar de modificar la anterior.

## Conceptos clave

### Inmutabilidad por defecto

```rust
let nombre = "Maeva";
// nombre = "Otra"; // error: no se puede asignar dos veces
```

Si no necesitas cambiar el valor, Rust te obliga a no cambiarlo: una red de seguridad contra modificaciones inesperadas.

### `mut` para permitir cambios

```rust
let mut intentos = 1;
intentos = intentos + 1; // ahora sí es válido
```

`mut` no cambia el tipo ni el valor, solo habilita la escritura sobre esa variable.

### Constantes con `const`

```rust
const PUNTAJE_MAXIMO: u32 = 100;
```

Siempre llevan tipo explícito y se escriben en MAYÚSCULAS por convención. Se pueden usar en cualquier ámbito.

### Shadowing

```rust
let puntaje = 85;
let puntaje = "95 puntos"; // nueva variable, incluso cambia de tipo
```

No se modifica la variable anterior: se **tapa** con una nueva, y por eso el tipo sí puede cambiar.

### Ámbitos con llaves

Un bloque `{ ... }` crea un ámbito: lo declarado dentro vive solo ahí y, al salir, vuelve a verse lo de fuera.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

```toml
[package]
name = "variables_mutabilidad"
version = "0.1.0"
edition = "2021"
```

Solo define el paquete: nombre, versión y edición, sin dependencias externas.

### `src/main.rs`

Primero se declaran dos constantes a nivel de módulo (`PUNTAJE_MAXIMO` y `LIMITE_INTENTOS`). Luego, dentro de `main`:

1. `let nombre = "Maeva";` declara una variable inmutable y se imprime.
2. `let mut intentos = 1;` se incrementa con `intentos = intentos + 1;` y se imprime el nuevo valor.
3. El shadowing se ve en tres pasos:

   ```rust
   let puntaje = 85;
   let puntaje = puntaje + 10;
   let puntaje = format!("{puntaje} puntos de {PUNTAJE_MAXIMO}");
   ```

   El primer `puntaje` es `i32`, el segundo también, y el tercero es un `String`. El nombre se reutiliza, pero son variables distintas.
4. Un bloque interno demuestra el ámbito:

   ```rust
   {
       let nombre = "Estudiante de Rust";
       println!("Nombre dentro del bloque interno: {nombre}");
   }
   println!("Nombre fuera del bloque interno: {nombre}");
   ```

   Dentro se ve el nombre del bloque; fuera vuelve a verse `"Maeva"`.
5. `let mut intentos_restantes = LIMITE_INTENTOS;` copia la constante a una variable mutable y le resta 1.
6. Al final, `mensaje` se transforma con shadowing de `&str` a `usize` usando `.len()`.

El bloque de comentarios del final propone un ejercicio autónomo con esos mismos pasos.

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace**:

```bash
cargo run -p variables_mutabilidad
```

Salida esperada (resumida):

```text
Nombre inicial: Maeva
Intentos iniciales: 1
Intentos después de actualizar: 2
Puntaje final: 95 puntos de 100
Nombre dentro del bloque interno: Estudiante de Rust
Nombre fuera del bloque interno: Maeva
intentos antes: 3
intentos: 2
Length del mensaje 15
```

Para revisar sin ejecutar:

```bash
cargo check -p variables_mutabilidad
```

## Errores comunes y puntos a tener en cuenta

- **Olvidar `mut`**: si asignas dos veces a una variable inmutable, el error es `cannot assign twice to immutable variable`.
- **Creer que `mut` cambia el tipo**: no lo hace; para cambiar de tipo necesitas shadowing con un nuevo `let`.
- **Confundir shadowing con asignación**: `let x = ...` crea otra variable; `x = ...` modifica la existente y exige `mut`.
- **Poner tipo a una constante "por comodidad" y omitirlo**: en `const` el tipo es obligatorio, a diferencia de `let`.
- **Esperar que una variable del bloque interno sobreviva**: al cerrar `{}` deja de existir.
- **Usar `let` cuando querías una constante global**: si el valor es fijo y compartido, `const` comunica mejor la intención.
