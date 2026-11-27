# Sección 5.6 — Control de flujo conciso: `if let`, `while let` y `let-else`

## ¿De qué trata este paquete?

Cuando solo te interesa **un** caso de un enum o de un `Option`, escribir un `match` completo con
su rama vacía resulta ruidoso. Rust ofrece tres atajos: `if let` para un caso puntual, `while let`
para repetir mientras el patrón coincida y `let-else` para extraer un valor o salir del paso.

Este paquete usa los tres con `Option` y con un `Vec`, y muestra el orden en que se vacía una pila.

## Conceptos clave

- **`if let`.** Ejecuta el bloque solo si el patrón coincide; ignora el resto sin obligarte a
  escribir `None => {}`.

  ```rust
  if let Some(nombre) = usuario {
      println!("Hola, {nombre}");
  }
  ```

- **`while let`.** Repite mientras el patrón siga coincidiendo. Es ideal para consumir una
  colección hasta vaciarla.

  ```rust
  while let Some(x) = pila.pop() {
      println!("{x}");
  }
  ```

- **`let-else`.** Intenta desempaquetar; si falla, ejecuta un bloque que **debe divergir**
  (`return`, `break`, `continue` o `panic!`).

  ```rust
  let Some(valor) = opcion else {
      return;
  };
  ```

- **Divergencia obligatoria.** El `else` de `let-else` no puede simplemente continuar: tiene que
  cortar el flujo, porque la variable no existiría después.

- **Legibilidad antes que brevedad.** Si necesitas distinguir varios casos con lógica distinta,
  `match` sigue siendo la opción clara.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `control_flujo_conciso`, versión `0.1.0`, edición `2021`, sin
dependencias. Todo ocurre en `src/main.rs`, dentro de `main`.

Primero, `if let` sobre un `Option<String>` que sí contiene valor:

```rust
let configuracion = Some(String::from("modo_oscuro"));

if let Some(valor) = configuracion {
    println!("Configuración encontrada: {valor}");
}
```

Como no hay rama para `None`, si la opción estuviera vacía simplemente no se imprimiría nada. Aquí
el `String` se mueve a `valor`, así que `configuracion` ya no se usa después.

Luego, `while let` vacía un vector usando `pop`, que devuelve `Option<T>`:

```rust
let mut pila = vec![1, 2, 3];

while let Some(numero) = pila.pop() {
    println!("Extrayendo de la pila: {numero}");
}
```

`pop` extrae del final, por eso la salida es 3, 2 y 1: comportamiento LIFO (último en entrar,
primero en salir). Cuando el vector queda vacío, `pop` devuelve `None` y el bucle termina solo.

Por último, `let-else` extrae un `&str` o abandona `main`:

```rust
let opcion_usuario = Some("Rust");

let Some(lenguaje) = opcion_usuario else {
    println!("No se recibió lenguaje.");
    return;
};

println!("Lenguaje seleccionado: {lenguaje}");
```

En este caso la opción tiene valor, así que la variable `lenguaje` queda disponible con `"Rust"`.
Si hubiera sido `None`, se imprimiría el aviso y `return` terminaría la función; el `println!`
final nunca se ejecutaría.

## Cómo ejecutarlo paso a paso

1. Sitúate en la raíz del workspace `CursoRust`.
2. Ejecuta:
   ```bash
   cargo run -p control_flujo_conciso
   ```
3. Salida esperada:
   ```text
   Configuración encontrada: modo_oscuro
   Extrayendo de la pila: 3
   Extrayendo de la pila: 2
   Extrayendo de la pila: 1
   Lenguaje seleccionado: Rust
   ```
4. Para verificar la compilación:
   ```bash
   cargo check -p control_flujo_conciso
   ```

El ejercicio final pide repetir el patrón: un `Option<String>` con `if let`, un vector vaciado con
`while let` y un `let-else` que extraiga un `Option<&str>` o termine la función.

## Errores comunes y puntos a tener en cuenta

- **`else` que no diverge.** `let Some(x) = opt else { println!("nada") };` no compila: falta
  `return`, `break`, `continue` o `panic!`.
- **Olvidar que `while let` puede no terminar.** Si el patrón nunca deja de coincidir (por ejemplo,
  no modificas la colección), el bucle es infinito.
- **Esperar el orden de entrada en `pop`.** `pop` saca del final; si quieres el orden original, usa
  un iterador o `remove(0)` con cuidado.
- **Usar `if let` cuando hay dos casos relevantes.** Si necesitas hacer algo distinto en `Some` y en
  `None`, un `match` comunica mejor la intención.
- **Mover el `Option` sin querer.** `if let Some(v) = opcion` consume el `String`; si lo necesitas
  luego, usa `if let Some(v) = &opcion`.
- **Requerir una versión antigua de Rust.** `let-else` se estabilizó en Rust 1.65; con una toolchain
  muy vieja no compilará.
