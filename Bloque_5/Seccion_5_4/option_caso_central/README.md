# Sección 5.4 — `Option<T>`: representar la ausencia de un valor

## ¿De qué trata este paquete?

Muchas funciones no siempre tienen una respuesta: buscar una calificación puede encontrar el dato o
no encontrarlo. En lugar de devolver `0`, `-1` o una cadena vacía (valores que se confunden con
datos reales), Rust usa `Option<T>`.

`Option<T>` es un enum con dos variantes: `Some(valor)` cuando sí hay algo y `None` cuando no.
Este paquete implementa una búsqueda de calificaciones y muestra cómo `match` obliga a considerar
los dos caminos.

## Conceptos clave

- **`Some` y `None`.** Todo `Option<T>` es una de esas dos cosas; no existe un tercer estado.

  ```rust
  let a: Option<u32> = Some(95);
  let b: Option<u32> = None;
  ```

- **El tipo del interior.** `Option<u32>` no es un `u32`: hay que "abrir" la caja para usar el
  valor. El compilador no deja olvidar el caso `None`.

  ```rust
  match b {
      Some(n) => println!("{n}"),
      None => println!("sin valor"),
  }
  ```

- **Ausencia explícita en la firma.** `fn buscar(...) -> Option<u32>` documenta que puede no haber
  resultado; quien llama está obligado a decidir qué hacer.

- **`None` no es un valor especial inventado.** No se compara contra `0` ni contra `""`; se
  distingue por la variante, así que un `Some(0)` sigue siendo un dato válido.

- **Métodos útiles.** `unwrap_or`, `map`, `is_some` e `if let` permiten trabajar con `Option` sin
  escribir un `match` completo (aunque aquí se usa `match` para verlo con claridad).

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `option_caso_central`, versión `0.1.0`, edición `2021`, sin dependencias.
Todo el código está en `src/main.rs`.

La función de búsqueda devuelve `Option<u32>` y decide según el nombre recibido:

```rust
fn buscar_calificacion(nombre: &str) -> Option<u32> {
    if nombre == "Ana" {
        Some(95)
    } else if nombre == "Luis" {
        Some(88)
    } else {
        None
    }
}
```

Nota que recibe `&str` (un préstamo de texto) y no `String`, porque solo necesita leerlo. El valor
de retorno envuelve el número en `Some`; el caso desconocido usa `None`.

En `main` se hacen dos consultas: una con un nombre registrado y otra con un nombre que no existe.

```rust
let resultado_ana = buscar_calificacion("Ana");
let resultado_sofia = buscar_calificacion("Sofía");
```

Cada resultado se procesa con `match`. En la rama `Some(calificacion)`, el patrón extrae el `u32`
interno; en `None` no hay nada que extraer y solo se imprime el aviso:

```rust
match resultado_ana {
    Some(calificacion) => println!("Ana tiene calificación de {calificacion}."),
    None => println!("Ana no tiene calificación registrada."),
}
```

El segundo `match` es idéntico en estructura, pero toma el camino `None`. Esa es la ventaja: el
mismo código cubre ambos escenarios y el compilador verifica que ninguno quede sin atender.

## Cómo ejecutarlo paso a paso

1. Sitúate en la raíz del workspace `CursoRust`.
2. Ejecuta:
   ```bash
   cargo run -p option_caso_central
   ```
3. Salida esperada:
   ```text
   Ana tiene calificación de 95.
   Sofía no tiene calificación registrada.
   ```
4. Para verificar la compilación:
   ```bash
   cargo check -p option_caso_central
   ```

El ejercicio final pide una función `buscar_descuento(producto: &str) -> Option<u32>` que devuelva
`Some(porcentaje)` para algunos productos y `None` para otros, usada desde `main` con `match`.

## Errores comunes y puntos a tener en cuenta

- **Usar el valor sin desenvolverlo.** `resultado + 1` no compila si `resultado` es `Option<u32>`;
  primero hay que usar `match`, `if let` o `unwrap_or`.
- **Abusar de `unwrap()`.** Si el valor es `None`, `unwrap()` entra en pánico. En este ejemplo los
  datos son seguros, pero en código real conviene manejar el caso.
- **Inventar centinelas.** Devolver `0` para "no encontrado" impide distinguir un cero legítimo;
  `Option` elimina esa ambigüedad.
- **Olvidar la rama `None`.** `match` es exhaustivo: si falta `None`, el compilador lo reporta.
- **Confundir `Option<T>` con `Result<T, E>`.** `Option` dice "puede faltar"; `Result` dice "puede
  fallar y aquí está el error".
- **Anidar `Option<Option<T>>` sin necesidad.** Si una búsqueda ya devuelve `Option`, no hace falta
  envolverla otra vez; simplifica el tipo.
