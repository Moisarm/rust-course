# Sección 11.1 — Verificación continua del proyecto

## ¿De qué trata este paquete?

Cuando escribes código, no basta con que "parezca" correcto: hay que comprobarlo
una y otra vez. La verificación continua consiste en ejecutar comandos rápidos
de Cargo después de cada cambio pequeño, en lugar de esperar al final del
proyecto para descubrir los errores.

Este paquete es una librería mínima pensada como excusa para practicar ese
ciclo: `cargo check`, `cargo build`, `cargo test` y `cargo doc`. El código real
es corto (calcular promedios), pero lo importante es el hábito de verificar.

## Conceptos clave

**1. `cargo check`.** Revisa tipos y errores de compilación sin generar un
binario final. Es el comando más rápido para el día a día.

```bash
cargo check -p verificacion_continua
```

**2. `cargo build`.** Compila de verdad y deja artefactos en `target/`. Úsalo
cuando necesites ejecutar o cuando sospeches que `check` no cubre algo:
`cargo build -p verificacion_continua`.

**3. `cargo test`.** Compila y ejecuta las pruebas. En una librería también
ejecuta los doc tests si los hay.

```rust
#[test]
fn suma_basica() {
    assert_eq!(2 + 2, 4);
}
```

**4. `cargo doc`.** Genera documentación HTML a partir de los comentarios `///`
y `//!`; no ejecuta pruebas, solo construye el sitio. La rutina ideal es
repetir `check` mientras editas, `test` antes de confirmar y `doc`/`build`
antes de entregar.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: nombre `verificacion_continua`, versión `0.1.0`,
edición 2021 y ninguna dependencia externa.

En `src/lib.rs` hay dos funciones públicas. La primera calcula un promedio y
devuelve `Option<f64>`, porque una lista vacía no tiene promedio posible:

```rust
pub fn promedio(calificaciones: &[f64]) -> Option<f64> {
    if calificaciones.is_empty() {
        return None;
    }

    let suma: f64 = calificaciones.iter().sum();
    Some(suma / calificaciones.len() as f64)
}
```

Se comprueba el caso borde primero, se suma con `iter().sum()` y se divide
entre la cantidad de elementos convertida a `f64`. La segunda función aplica
una regla de negocio sencilla:

```rust
pub fn es_aprobatorio(promedio: f64) -> bool {
    promedio >= 70.0
}
```

Al final está el módulo de pruebas unitarias. `#[cfg(test)]` hace que solo se
compile al probar, y `use super::*` trae las funciones del módulo padre:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promedio_de_lista_vacia_es_none() {
        let calificaciones: [f64; 0] = [];
        assert_eq!(promedio(&calificaciones), None);
    }
}
```

Hay tres pruebas: promedio con datos, lista vacía y validación del umbral.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Verifica que compila sin generar binario:

```bash
cargo check -p verificacion_continua
```

3. Compila el paquete con `cargo build -p verificacion_continua`.
4. Ejecuta todas las pruebas:

```bash
cargo test -p verificacion_continua
```

Salida esperada (resumen):

```text
running 3 tests
test tests::calcula_promedio_de_lista_con_datos ... ok
test tests::promedio_de_lista_vacia_es_none ... ok
test tests::valida_promedio_aprobatorio ... ok

test result: ok. 3 passed; 0 failed; 0 ignored
```

5. Ejecuta solo una prueba concreta:

```bash
cargo test -p verificacion_continua promedio_de_lista_vacia_es_none
```

6. Genera la documentación y ábrela:

```bash
cargo doc -p verificacion_continua --no-deps --open
```

Este paquete es **solo librería**: no tiene `src/main.rs`, así que no existe un
`cargo run` válido. Para ver el comportamiento, usa las pruebas.

## Errores comunes y puntos a tener en cuenta

- **Ejecutar fuera de la raíz del workspace.** Si lanzas los comandos desde
  otra carpeta, `-p verificacion_continua` puede no encontrar el paquete.
- **Confundir `check` con `build`.** `check` no produce binario; si necesitas
  artefactos, usa `build`.
- **Olvidar el caso de la lista vacía.** Sin la guarda, dividir entre cero
  produciría `NaN` en lugar de `None`.
- **Esperar que `cargo doc` ejecute los ejemplos.** Para validar doc tests usa
  `cargo test` (o `cargo test --doc`).
