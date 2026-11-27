# Sección 11.5 — Librería documentada: tareas de estudio

## ¿De qué trata este paquete?

Este es el ejemplo integrador del bloque. Reúne en una sola librería lo visto
en las secciones anteriores: una API pública documentada con `///`, pruebas
unitarias dentro del módulo, pruebas de integración en `tests/` y doc tests
dentro de la documentación.

El dominio es cotidiano: tareas de estudio que pueden estar pendientes o
completadas. Con ellas se calcula un porcentaje de progreso y se genera un
resumen legible. Es un paquete **solo de librería**, sin programa principal.

## Conceptos clave

**1. API pública documentada.** Solo lo marcado como `pub` es visible desde
fuera. Documentar esos elementos con `///` es lo que verá quien use el crate.

```rust
/// Representa una tarea de estudio.
pub struct Tarea {
    pub descripcion: String,
    pub completada: bool,
}
```

**2. Pruebas en capas.** Las unitarias comprueban piezas internas; las de
integración comprueban el uso real desde otro crate. Juntas dan más confianza
que cualquiera por separado; se marcan con `#[cfg(test)]` y `#[test]`.

**3. Doc test como contrato.** Los ejemplos de la documentación se ejecutan.
Si la API cambia y el ejemplo no, la suite falla y obliga a actualizarlo. Un
doc test es un bloque de código dentro de `///`.

El formato `{porcentaje:.1}` muestra un decimal, útil para mensajes como
`100.0%`, y `Option` permite representar "no hay datos" con `None`.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `libreria_documentada`, edición 2021, sin dependencias.
Todo el código está en `src/lib.rs`, salvo las pruebas de integración.

El crate se presenta con `//!` y define `struct Tarea` con dos campos públicos
documentados. `Tarea::nueva` crea la tarea siempre como pendiente:

```rust
pub fn nueva(descripcion: &str) -> Self {
    Self {
        descripcion: descripcion.to_string(),
        completada: false,
    }
}
```

`completar` necesita `&mut self` porque modifica el estado: pone
`self.completada = true`.

`progreso` cuenta las tareas completadas con `filter(...).count()` y calcula el
porcentaje. Antes revisa la lista vacía:

```rust
pub fn progreso(tareas: &[Tarea]) -> Option<f64> {
    if tareas.is_empty() {
        return None;
    }

    let completadas = tareas.iter().filter(|tarea| tarea.completada).count();

    Some(completadas as f64 * 100.0 / tareas.len() as f64)
}
```

`resumen` reutiliza `progreso` y formatea el resultado con un decimal
(`{porcentaje:.1}%`). Si no hay tareas, devuelve `"No hay tareas registradas."`.

El módulo interno tiene cuatro pruebas unitarias: estado inicial, cambio de
estado, lista vacía y mensaje sin tareas. En `tests/integration_test.rs` hay
dos pruebas que usan la API como usuario externo: una comprueba que `progreso`
devuelve `Some(50.0)` con una tarea completada de dos, y otra verifica el texto
del resumen al tener todo completo.

Además hay dos doc tests, uno en `Tarea::nueva` y otro en `progreso`.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta toda la suite (unitarias, integración y doc tests):

```bash
cargo test -p libreria_documentada
```

Salida esperada (resumida; el orden puede variar):

```text
running 4 tests (unitarias)
test result: ok. 4 passed; 0 failed

running 2 tests (integración)
test result: ok. 2 passed; 0 failed

running 2 tests (doc tests)
test result: ok. 2 passed; 0 failed
```

3. Ejecuta por capas o filtra una prueba concreta:

```bash
cargo test -p libreria_documentada --lib
cargo test -p libreria_documentada --test integration_test
cargo test -p libreria_documentada --doc
cargo test -p libreria_documentada progreso_con_tareas_mixtas
```

4. Genera y abre la documentación:

```bash
cargo doc -p libreria_documentada --no-deps --open
```

5. Revisa calidad y formato, como cierre del bloque:

```bash
cargo clippy -p libreria_documentada
cargo fmt --package libreria_documentada
```

No hay `cargo run`: el paquete no define binario.

## Errores comunes y puntos a tener en cuenta

- **Llamar `completar` sin `mut`.** La variable debe declararse con
  `let mut tarea = Tarea::nueva(...)`.
- **Esperar un número con lista vacía.** `progreso` devuelve `None`; usa
  `resumen` si quieres un texto listo para mostrar.
- **Comparar `f64` exactos.** En porcentajes como `50.0` suele funcionar, pero
  para cálculos generales conviene una tolerancia.
- **Olvidar `use libreria_documentada::...`.** La prueba de integración es un
  crate externo y necesita importar todo lo que usa.
- **Dejar los ejemplos `///` atrás.** Si cambias `Tarea::nueva` o `progreso`,
  actualiza los doc tests o `cargo test` fallará.
