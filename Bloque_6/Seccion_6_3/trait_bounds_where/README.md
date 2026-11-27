# Sección 6.3 — Trait bounds y cláusulas `where`

## ¿De qué trata este paquete?

Un genérico por sí solo no sabe hacer nada: no puede imprimirse ni compararse
hasta que le decimos qué capacidades tiene. Los *trait bounds* son esas
restricciones: "acepto cualquier `T`, siempre que sepa mostrarse".

Cuando la lista crece, la firma se vuelve difícil de leer. Para eso existe
`where`: los mismos límites debajo de la función, ordenados y legibles.

## Conceptos clave

**1. Bound en línea.** Se escribe junto al parámetro de tipo con `T: Trait`:

`fn imprimir_valor<T: Display>(valor: T) { ... }`

**2. Cláusula `where`.** Mueve las restricciones debajo de la firma. Es
equivalente a la forma en línea, pero escala mejor con varios tipos:

`where T: Display, U: Display`.

**3. Varios bounds con `+`.** Un tipo puede necesitar mostrarse (`Display`) y
compararse (`PartialOrd`): `T: Display + PartialOrd`.

**4. Traits de la biblioteca estándar.** `Display` permite `{}`; `PartialOrd`
habilita `>=`, `<`, etc. Ya vienen implementados para los tipos básicos.

**5. El bound es una promesa.** Dentro de la función puedes usar únicamente lo
que el bound garantiza. Si no está en la lista, el compilador lo rechaza.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: paquete `trait_bounds_where`, edición 2021, sin
dependencias. Todo ocurre en `src/main.rs`.

Se importa `Display` para poder nombrarlo en los bounds:

```rust
use std::fmt::Display;
```

La primera función usa la forma en línea. `T: Display` es lo que permite usar
`{valor}` en `println!`; sin ese bound, el macro no sabría formatear un tipo
arbitrario:

```rust
fn imprimir_valor<T: Display>(valor: T) {
    println!("Valor recibido: {valor}");
}
```

La segunda cambia a `where` porque necesita dos capacidades. `Display` sirve
para el texto y `PartialOrd` para el operador `>=`:

```rust
fn comparar_e_imprimir<T>(a: T, b: T)
where
    T: Display + PartialOrd,
{
    if a >= b {
        println!("{a} es mayor o igual que {b}");
    } else {
        println!("{a} es menor que {b}");
    }
}
```

La tercera combina dos tipos distintos, cada uno con su bound. Aquí se aprecia
la ventaja de `where`: la firma queda limpia y las condiciones se leen como
una lista:

```rust
fn combinar_descripciones<T, U>(primero: T, segundo: U) -> String
where
    T: Display,
    U: Display,
{
    format!("{primero} | {segundo}")
}
```

En `main` se prueban los tres casos. `imprimir_valor` recibe un `&str` y un
entero; `comparar_e_imprimir` recibe enteros y flotantes, demostrando que el
mismo código sirve para tipos que cumplen los bounds:

```rust
imprimir_valor("Rust");
imprimir_valor(2026);

comparar_e_imprimir(10, 7);
comparar_e_imprimir(3.5, 8.2);

let descripcion = combinar_descripciones("Bloque", 6);
println!("Descripción combinada: {descripcion}");
```

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p trait_bounds_where
```

Salida esperada:

```text
Valor recibido: Rust
Valor recibido: 2026
10 es mayor o igual que 7
3.5 es menor que 8.2
Descripción combinada: Bloque | 6
```

3. Verifica la compilación sin ejecutar: `cargo check -p trait_bounds_where`.

## Errores comunes y puntos a tener en cuenta

- **Usar un método sin el bound correspondiente.** Si llamas a `>=` con solo
  `T: Display`, el error dirá que `PartialOrd` no está satisfecho.
- **`Display` no es lo mismo que `Debug`.** `{}` requiere `Display`; `{:?}`
  requiere `Debug`. Un tipo puede tener uno y no el otro.
- **`where` no añade comportamiento.** Es azúcar sintáctica: los límites son
  los mismos que en la forma `T: Trait`.
- **No abuses de los bounds.** Pide solo lo que la función realmente usa; más
  restricciones significan menos tipos aceptados.
- **Los flotantes no implementan `Ord`.** Por eso se usa `PartialOrd`, que sí
  cubre `f64`; y recuerda que `String` no es `Copy`.
