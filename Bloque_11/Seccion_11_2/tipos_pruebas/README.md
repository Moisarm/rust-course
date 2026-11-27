# Sección 11.2 — Pruebas unitarias, de integración y doc tests

## ¿De qué trata este paquete?

Rust ofrece varias formas de comprobar que el código hace lo que promete. Las
pruebas unitarias viven junto a la función que prueban, las de integración usan
el crate "desde fuera" como lo haría otro proyecto, y los doc tests convierten
los ejemplos de la documentación en pruebas ejecutables.

Este paquete es una librería pequeña con tres funciones y los tres tipos de
prueba. Sirve para ver dónde va cada prueba y qué garantiza cada una.

## Conceptos clave

**1. Prueba unitaria.** Vive en el mismo archivo, dentro de un módulo marcado
con `#[cfg(test)]`, y puede acceder a funciones privadas.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prueba_interna() {
        assert_eq!(2 + 2, 4);
    }
}
```

**2. Prueba de integración.** Va en `tests/`, se compila como un crate externo
y solo puede usar la API pública (`pub`). Simula a un consumidor real.

```rust
use tipos_pruebas::sumar;

#[test]
fn suma_externa() {
    assert_eq!(sumar(1, 2), 3);
}
```

**3. Doc test.** Es un bloque de código dentro de un comentario `///`. Rust lo
extrae, lo compila y lo ejecuta como una prueba más. Por ejemplo, un `///`
seguido de una valla con `assert_eq!(2 + 2, 4);` se convierte en una prueba.

**4. Aserciones.** `assert_eq!` compara dos valores y muestra ambos si fallan;
`assert!` exige que una condición sea verdadera. Por ejemplo,
`assert_eq!(sumar(2, 3), 5)` y `assert!(sumar(2, 3) > 0)`.

`#[cfg(test)]` hace que el módulo solo exista en modo prueba: en un build
normal no se compila ni se ejecuta.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `tipos_pruebas` con edición 2021 y sin dependencias.
`src/lib.rs` define dos funciones públicas documentadas. `sumar` es directa:
recibe dos `i32` y devuelve `a + b`.

`titulo_simple` toma el primer carácter, lo pone en mayúscula y conserva el
resto. Si el texto está vacío, devuelve un `String` vacío:

```rust
pub fn titulo_simple(texto: &str) -> String {
    let mut caracteres = texto.chars();

    match caracteres.next() {
        Some(primero) => primero.to_uppercase().collect::<String>() + caracteres.as_str(),
        None => String::new(),
    }
}
```

También existe `normalizar_espacios`, que es privada y une palabras separadas
por varios espacios; por eso solo se prueba desde el módulo interno.

Cada función pública lleva un bloque `# Examples`. En `sumar` el doc test
importa la función con `use tipos_pruebas::sumar;`, llama a `sumar(2, 3)` y
comprueba con `assert_eq!` que el resultado es `5`.

El módulo `#[cfg(test)] mod tests` contiene tres pruebas unitarias, incluida
una para la función privada. En `tests/integration_test.rs` hay dos pruebas que
importan `sumar` y `titulo_simple` desde fuera del crate.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta todo: unitarias, integración y doc tests:

```bash
cargo test -p tipos_pruebas
```

Salida esperada (resumida; el orden de las pruebas puede variar):

```text
running 3 tests
test tests::sumar_funciona_con_positivos ... ok
test tests::normaliza_espacios_internamente ... ok
test tests::titulo_simple_con_texto_vacio ... ok
test result: ok. 3 passed; 0 failed

running 2 tests
test suma_desde_prueba_de_integracion ... ok
test titulo_simple_desde_prueba_de_integracion ... ok
test result: ok. 2 passed; 0 failed

running 2 tests
test ... sumar (line 21) ... ok
test ... titulo_simple (line 34) ... ok
test result: ok. 2 passed; 0 failed
```

3. Ejecuta solo las unitarias de la librería:

```bash
cargo test -p tipos_pruebas --lib
```

4. Ejecuta solo el archivo de integración:

```bash
cargo test -p tipos_pruebas --test integration_test
```

5. Ejecuta solo los doc tests o filtra una prueba concreta:

```bash
cargo test -p tipos_pruebas --doc
cargo test -p tipos_pruebas sumar_funciona_con_positivos
cargo test -p tipos_pruebas titulo_simple_desde_prueba_de_integracion
```

Este paquete es **solo librería**, no tiene binario, así que no se usa
`cargo run`. La documentación se genera con
`cargo doc -p tipos_pruebas --no-deps --open`.

## Errores comunes y puntos a tener en cuenta

- **Probar funciones privadas desde `tests/`.** La integración no las ve; esas
  pruebas van en el módulo interno.
- **Olvidar `use tipos_pruebas::...` en la integración.** Cada archivo de
  `tests/` es un crate aparte y necesita importar la API pública.
- **Pensar que `#[cfg(test)]` se ejecuta siempre.** Solo se compila al probar.
- **Doc test sin `use`.** El bloque se compila como crate externo; importa lo
  que uses, por ejemplo `use tipos_pruebas::sumar;`.
- **Confundir filtro con archivo.** `cargo test nombre` busca coincidencias en
  el nombre; `--test integration_test` selecciona el archivo.
