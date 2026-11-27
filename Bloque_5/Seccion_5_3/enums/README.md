# Sección 5.3 — Enums: un valor, varias formas posibles

## ¿De qué trata este paquete?

Un `enum` sirve para decir "este valor puede ser una de varias cosas distintas". Es perfecto para
estados: un pedido puede estar pendiente, en camino o entregado, y cada variante puede llevar
información propia.

Este paquete modela `EstadoPedido` con una variante simple, una que guarda un `String` y otra con
campos nombrados. Luego usa `match` para describir cada caso. Es la antesala de `Option<T>`, que en
realidad es un enum con dos variantes.

## Conceptos clave

- **Variantes simples.** No llevan datos; funcionan como etiquetas.

  ```rust
  enum Luz { Roja, Amarilla, Verde }
  ```

- **Variantes con datos.** Cada variante puede tener su propio tipo y número de datos.

  ```rust
  enum Evento {
      Texto(String),
      Coordenada(f64, f64),
  }
  ```

- **Variantes con campos nombrados.** Útiles cuando el dato necesita contexto.

  ```rust
  enum Pago {
      Tarjeta { banco: String, digitos: u16 },
  }
  ```

- **Un enum solo puede ser una variante a la vez.** A diferencia de un struct, donde todos los
  campos coexisten, aquí el valor es `Pendiente` **o** `EnCamino` **o** `Entregado`.

- **`match` obliga a cubrir todas las variantes.** El compilador conoce la lista completa y exige
  una rama por cada una (o un `_`).

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` define el paquete `enums`, versión `0.1.0`, edición `2021`, sin dependencias. Todo
está en `src/main.rs`.

Se declara el enum con las tres formas que interesa practicar:

```rust
enum EstadoPedido {
    Pendiente,
    EnCamino(String),
    Entregado { fecha: String, recibido_por: String },
}
```

La función `describir_estado` recibe una **referencia** al enum. Eso evita mover el valor y permite
reutilizarlo después:

```rust
fn describir_estado(estado: &EstadoPedido) {
    match estado {
        EstadoPedido::Pendiente => {
            println!("El pedido todavía está pendiente.");
        }
        EstadoPedido::EnCamino(destino) => {
            println!("El pedido va en camino a {destino}.");
        }
        EstadoPedido::Entregado { fecha, recibido_por } => {
            println!("El pedido fue entregado el {fecha} y lo recibió {recibido_por}.");
        }
    }
}
```

Cada patrón extrae los datos de su variante: `destino` sale del `String` de `EnCamino`, mientras
que `fecha` y `recibido_por` salen de los campos nombrados de `Entregado`. Gracias a las reglas de
*match ergonomics*, aunque `estado` sea `&EstadoPedido`, se puede escribir el patrón sin `&`
delante y las variables quedan como referencias.

En `main` se crean tres valores, uno por variante, y se pasan por referencia a la función:

```rust
let pedido_2 = EstadoPedido::EnCamino(String::from("Puebla"));
```

Así se comprueba que un mismo tipo puede representar situaciones muy distintas sin campos vacíos ni
valores "mágicos".

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta:
   ```bash
   cargo run -p enums
   ```
3. Salida esperada:
   ```text
   El pedido todavía está pendiente.
   El pedido va en camino a Puebla.
   El pedido fue entregado el 2026-05-24 y lo recibió Ana.
   ```
4. Para comprobar solo la compilación:
   ```bash
   cargo check -p enums
   ```

El ejercicio autónomo propone un enum `MetodoPago` con `Efectivo`, `Transferencia(String)` y
`Tarjeta { banco, ultimos_digitos }`, más una función que lo describa con `match`.

## Errores comunes y puntos a tener en cuenta

- **Intentar acceder a un dato sin `match`.** No hay acceso directo como `estado.destino`; primero
  hay que identificar la variante con `match`, `if let` o similar.
- **Olvidar una variante en `match`.** El error `non-exhaustive patterns` indica justamente que
  falta cubrir un caso; añade la rama o un `_ => ...`.
- **Mover el enum sin querer.** Si pasas `EstadoPedido` por valor, el valor se mueve; usa
  `&EstadoPedido` si lo necesitas después.
- **Mezclar sintaxis de variante.** `EnCamino { destino }` y `Entregado(String)` no son
  intercambiables: respeta si la variante se declaró con paréntesis o con llaves.
- **Usar un struct cuando los estados son excluyentes.** Si todos los campos pudieran estar
  presentes a la vez, un struct tiene sentido; si son alternativas, un enum expresa mejor la regla.
- **Creer que `Pendiente` es un valor de texto.** Es un valor del tipo `EstadoPedido`, no un
  `String`; para mostrarlo se necesita lógica propia, como hace `describir_estado`.
