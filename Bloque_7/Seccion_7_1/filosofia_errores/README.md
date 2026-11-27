# Sección 7.1 — Filosofía de errores: recuperables y no recuperables

## ¿De qué trata este paquete?

En Rust no todos los problemas son iguales. Algunos son parte normal de la vida de un programa (el usuario escribió algo raro, un archivo no existe, una división entre cero) y conviene que quien llama decida qué hacer. Otros indican que el programa llegó a un estado imposible o roto, y lo más honesto es detenerlo.

Este paquete muestra esa distinción con tres funciones pequeñas: dos que devuelven `Result` y una que usa `panic!` a propósito. La idea de fondo es elegir la herramienta según quién puede reaccionar al problema.

## Conceptos clave

**Error recuperable.** Se modela con `Result<T, E>`: la operación puede fallar y el llamador decide si reintenta, avisa o usa un valor por defecto.

```rust
fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 { Err(String::from("División entre cero")) }
    else { Ok(a / b) }
}
```

**Error no recuperable.** Se expresa con `panic!`, que desenrolla la pila y, por defecto, termina el programa. Sirve para invariantes que nunca deberían romperse.

```rust
panic!("Estado imposible");
```

**`Ok` y `Err`.** Son las dos variantes de `Result`. `Ok(valor)` transporta el éxito; `Err(error)` transporta la explicación del fallo.

**Manejo explícito con `match`.** Obliga a contemplar ambos caminos, así que no se puede "olvidar" el error sin que el compilador lo note.

**`panic!` no es un `throw`.** No hay `try/catch`: o lo atrapas con `catch_unwind` (caso avanzado) o el hilo muere. Por eso se reserva para fallos de programación, no para entradas del usuario.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: nombre `filosofia_errores`, edición 2021 y ninguna dependencia. Todo vive en `src/main.rs`.

La primera función devuelve un error de negocio en lugar de romper el programa:

```rust
fn dividir(dividendo: i32, divisor: i32) -> Result<i32, String> {
    if divisor == 0 {
        Err(String::from("No se puede dividir entre cero."))
    } else {
        Ok(dividendo / divisor)
    }
}
```

La segunda evita el pánico de indexar fuera de rango comprobando antes el índice:

```rust
if indice < valores.len() {
    Ok(valores[indice])
} else {
    Err(format!("El índice {indice} está fuera del rango."))
}
```

La tercera representa el caso contrario: una configuración vacía se considera un fallo de programación y se usa `panic!`:

```rust
fn validar_configuracion(valor: &str) {
    if valor.trim().is_empty() {
        panic!("La configuración no puede estar vacía.");
    }
}
```

En `main` se llama dos veces a `dividir`: con `(20, 4)` imprime el resultado y con `(20, 0)` entra por la rama `Err`. Luego se pide el índice `5` de un arreglo de tres elementos, que también cae en `Err`. Finalmente se valida `"modo_seguro"`, que no está vacío, así que el `panic!` no se dispara y el programa termina normalmente.

Cada `match` imprime el mensaje correspondiente, de modo que la salida muestra los dos caminos del `Result` sin que el programa se caiga.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace:

```bash
cargo run -p filosofia_errores
```

Salida esperada:

```text
Resultado de la división: 5
Error recuperable: No se puede dividir entre cero.
Error recuperable: El índice 5 está fuera del rango.
La configuración pasó la validación.
```

Puedes comprobar que compila sin ejecutar con:

```bash
cargo check -p filosofia_errores
```

Si quieres ver el `panic!` en acción, cambia temporalmente la llamada a `validar_configuracion(" ")`; verás el mensaje y un código de salida distinto de cero. Recuerda revertir el cambio.

## Errores comunes y puntos a tener en cuenta

- No uses `panic!` para validar datos del usuario: un formulario vacío no es un fallo del programa, es un caso esperado.
- Un `Result` que nadie inspecciona puede pasar desapercibido; el atributo `#[must_use]` de `Result` genera un aviso, préstalo atención.
- Indexar un arreglo directamente (`valores[indice]`) hace panic; si el índice viene de fuera, valida antes o usa `get`.
- `unwrap()` y `expect()` también hacen panic. En esta sección no se usan, pero tenlo presente para no convertir errores recuperables en caídas.
- El mensaje de un `Err` debería explicar qué pasó y, si se puede, qué se esperaba; un `"error"` genérico no ayuda a nadie.
- Que una función devuelva `Result` no obliga a manejarlo en el sitio: puedes devolverlo hacia arriba, tema de la sección 7.3.
