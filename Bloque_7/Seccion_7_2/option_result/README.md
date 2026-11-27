# Sección 7.2 — Option<T> y Result<T, E>

## ¿De qué trata este paquete?

Hay dos preguntas distintas que un programa se hace todo el tiempo: "¿existe este valor?" y "¿salió bien esta operación?". Rust las separa en dos tipos diferentes para que no se confundan: `Option<T>` para la ausencia y `Result<T, E>` para el éxito o el fallo con explicación.

El paquete compara ambos con ejemplos cotidianos: buscar un usuario por id, convertir texto a número y calcular un descuento. En los tres casos `main` usa `match` para mostrar qué ocurre en cada rama.

## Conceptos clave

**`Option<T>`: puede haber o no haber.** Sus variantes son `Some(valor)` y `None`. No lleva mensaje de error porque no es un error: simplemente puede no existir.

```rust
fn primero(v: &[i32]) -> Option<i32> {
    v.first().copied()
}
```

**`Result<T, E>`: éxito o fallo con motivo.** `Ok(valor)` indica que todo salió bien; `Err(error)` lleva información sobre lo que falló.

```rust
let n: Result<i32, _> = "42".parse::<i32>();
```

**Cuándo usar cada uno.** Si el caso "no hay" es normal y no hace falta explicar nada, usa `Option`. Si quien llama necesita saber *por qué* falló, usa `Result`.

**`match` como herramienta de análisis.** Al hacer `match` sobre un `Option` o un `Result`, el compilador exige cubrir todas las variantes; no hay forma de olvidar `None` o `Err`.

**`&'static str`.** En `buscar_usuario` el nombre devuelto es un texto literal incrustado en el binario; vive mientras viva el programa, por eso el tiempo de vida `'static`.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` solo declara el paquete `option_result` con edición 2021. No hay dependencias externas; todo está en `src/main.rs`.

`buscar_usuario` devuelve `Option<&'static str>`. Solo los ids 1 y 2 existen; cualquier otro produce `None`:

```rust
fn buscar_usuario(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("Ana"),
        2 => Some("Luis"),
        _ => None,
    }
}
```

`convertir_a_numero` usa `parse::<i32>()`, que ya devuelve un `Result`, y traduce el error de parseo a un mensaje propio con `match`:

```rust
match texto.parse::<i32>() {
    Ok(numero) => Ok(numero),
    Err(_) => Err(format!("'{texto}' no es un número válido.")),
}
```

`calcular_descuento` valida dos reglas de negocio antes de calcular. Fíjate en el rango con `contains`:

```rust
} else if !(0.0..=100.0).contains(&porcentaje) {
    Err(String::from("El porcentaje debe estar entre 0 y 100."))
} else {
    Ok(precio * porcentaje / 100.0)
}
```

En `main` se ejecutan cuatro escenarios: un usuario existente (`Ana`), uno inexistente (`99`), la conversión de `"42"` y un descuento de `500.0` al `15.0` por ciento, que se imprime con dos decimales mediante `{descuento:.2}`.

Las ramas `Err` de la conversión y del descuento están escritas, pero `main` no las provoca: solo se prueban casos válidos para esas dos funciones. Es un buen punto de partida para experimentar cambiando los argumentos.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace:

```bash
cargo run -p option_result
```

Salida esperada:

```text
Usuario encontrado: Ana
No se encontró el usuario.
Número convertido: 42
Descuento aplicado: $75.00
```

Para revisar que todo compila:

```bash
cargo check -p option_result
```

Prueba a cambiar `"42"` por `"cuarenta"` o el precio por `-10.0`; verás aparecer las ramas `Err` que ya están programadas. Después vuelve a dejar los valores originales.

## Errores comunes y puntos a tener en cuenta

- No uses `Option` cuando necesitas explicar el fallo: `None` no dice si faltó el archivo, si el dato era inválido o si no había permiso.
- No uses `Result<_, ()>` como sustituto cómodo de `Option`: pierdes el motivo del error.
- Evita `unwrap()` sobre `Option` o `Result` si el caso vacío es posible; en este paquete se usa `match` justamente para eso.
- Recuerda que `parse` es genérico: `"42".parse::<i32>()` funciona, pero sin el tipo puede aparecer un error de inferencia.
- Ojo con comparar flotantes y con los rangos: `0.0..=100.0` incluye ambos extremos; `contains` deja la intención mucho más clara que dos comparaciones.
- Un `match` que devuelve `Some`/`Ok` en todas las ramas suele indicar que la función no necesita ese tipo; revisa si de verdad puede fallar.
