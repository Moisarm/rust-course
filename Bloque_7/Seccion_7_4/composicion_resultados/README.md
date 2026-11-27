# Sección 7.4 — Composición de resultados

## ¿De qué trata este paquete?

Ya sabes crear `Result` y propagar errores. El siguiente paso es *combinarlos*: transformar el valor de éxito, encadenar operaciones que también pueden fallar o dar un valor por defecto sin escribir un `match` completo.

Este paquete reúne en un solo `main` las herramientas más habituales —`match`, `unwrap`, `expect`, `map`, `map_err`, `and_then` y `unwrap_or`— sobre una misma operación de división, para que compares su comportamiento lado a lado.

## Conceptos clave

**`match`: control total.** La opción más explícita. Ves `Ok` y `Err` y decides qué hacer en cada caso.

```rust
match resultado {
    Ok(v) => println!("{v}"),
    Err(e) => println!("{e}"),
}
```

**`unwrap` y `expect`: extraer o caer.** Devuelven el valor de `Ok`; si hay `Err`, hacen panic. `expect` añade un mensaje propio que ayuda a diagnosticar.

```rust
let v = resultado.expect("la división debía ser válida");
```

**`map`: transformar el éxito.** Cambia el valor de `Ok` y deja intacto el `Err`. No puede introducir un nuevo fallo.

```rust
let doble = Ok::<i32, String>(21).map(|v| v * 2); // Ok(42)
```

**`map_err`: transformar el error.** Útil para convertir un error técnico en un mensaje de dominio.

```rust
texto.parse::<i32>().map_err(|_| String::from("no es entero"))
```

**`and_then`: encadenar lo que puede fallar.** Si el primer paso tiene éxito, pasa el valor a una función que devuelve otro `Result`. Es el equivalente a `?` en estilo funcional.

**`unwrap_or`: valor por defecto.** Devuelve el contenido de `Ok` o el valor indicado si hay `Err`, sin panic.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `composicion_resultados`, edición 2021, sin dependencias. Todo el código está en `src/main.rs`.

La función base devuelve `Result<i32, String>`:

```rust
fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("División entre cero."))
    } else {
        Ok(a / b)
    }
}
```

La función estrella combina tres herramientas en una cadena:

```rust
fn convertir_y_dividir(texto: &str, divisor: i32) -> Result<i32, String> {
    texto
        .parse::<i32>()
        .map_err(|_| format!("'{texto}' no es un entero válido."))
        .and_then(|numero| dividir(numero, divisor))
}
```

`parse` produce `Result<i32, ParseIntError>`; `map_err` sustituye ese error por un `String` legible; `and_then` solo se ejecuta si el parseo fue `Ok` y devuelve el `Result` de `dividir`. Así se evita un `match` anidado y se mantiene un único tipo de error.

En `main` se recorren los distintos estilos:

```rust
let valor_seguro = dividir(50, 10).unwrap();
let valor_con_mensaje = dividir(81, 9).expect("La división debería ser válida.");
let doble = dividir(40, 2).map(|valor| valor * 2);
let intento_fallido = convertir_y_dividir("abc", 3).unwrap_or(-1);
let encadenado = convertir_y_dividir("120", 6);
```

Los dos primeros son seguros porque las divisiones no fallan. `map` imprime `Ok(40)` porque el resultado conserva el envoltorio. `unwrap_or(-1)` cae en el valor por defecto al fallar el parseo de `"abc"`. La última línea imprime `Ok(20)` usando `{:?}`.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace:

```bash
cargo run -p composicion_resultados
```

Salida esperada:

```text
Resultado con match: 20
Valor extraído con unwrap en caso seguro: 5
Valor extraído con expect: 9
Resultado transformado con map: Ok(40)
Resultado con valor por defecto: -1
Resultado encadenado: Ok(20)
```

Para comprobar que compila sin ejecutar:

```bash
cargo check -p composicion_resultados
```

Experimento útil: cambia `dividir(50, 10)` por `dividir(50, 0)` y observa el panic de `unwrap`. Restaura el valor al terminar.

## Errores comunes y puntos a tener en cuenta

- `unwrap` y `expect` hacen panic: úsalos solo cuando el fallo sea realmente imposible o en prototipos y tests.
- `map` no sirve para encadenar funciones que devuelven `Result`; para eso está `and_then`, o acabarías con `Result<Result<T, E>, E>`.
- `map_err` cambia el error, no el valor de éxito; no lo uses para "arreglar" un fallo.
- Elige un tipo de error coherente en toda la cadena (`String` aquí); mezclar tipos obliga a conversiones constantes.
- `unwrap_or` evalúa su argumento siempre; si el valor por defecto es caro, usa `unwrap_or_else(|| ...)`.
- No abuses de las cadenas largas: si cuesta leerlas, un `match` con pasos nombrados puede ser más claro.
