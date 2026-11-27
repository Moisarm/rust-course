# Sección 11.4 — Formato y calidad con rustfmt y Clippy

## ¿De qué trata este paquete?

Escribir código que funciona es solo la mitad. También importa que se lea
igual en todo el proyecto y que no arrastre pequeños descuidos. Para eso Rust
trae dos herramientas: `rustfmt`, que reescribe el formato, y `clippy`, que
analiza el código y propone mejoras.

Este paquete contiene funciones sencillas pensadas para pasarles `cargo fmt`,
`cargo clippy` y `cargo fix`, y así ver qué hace cada herramienta sin ruido de
lógica complicada. Es una librería, no un programa con salida.

## Conceptos clave

**1. Formato automático.** `rustfmt` decide sangrías, espacios y saltos de
línea. El objetivo no es discutir estilo: `fn sumar(a: i32) -> i32 { a + 1 }`
se escribe igual en todo el proyecto.

**2. Clippy y los lints.** Clippy revisa patrones que compilan pero pueden
mejorarse: comparaciones redundantes, iteradores innecesarios, etc. Por
ejemplo, `if valor { true } else { false }` suele poder reducirse a `valor`.

**3. `cargo fix`.** Aplica algunas sugerencias automáticas del compilador.
Ayuda con avisos mecánicos, pero no sustituye una revisión humana:
`cargo fix -p formato_calidad --allow-dirty`.

**4. Consistencia del equipo.** Si todos ejecutan las mismas herramientas, las
revisiones se centran en la lógica y no en espacios o nombres. Después de
formatear o aplicar arreglos hay que volver a compilar y probar.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `formato_calidad`, edición 2021 y ninguna dependencia.
No hay `rustfmt.toml` ni configuración de Clippy: se usan las reglas por
defecto de las herramientas.

`src/lib.rs` define cuatro funciones públicas sin documentación `///`. La
primera calcula el área de un círculo usando la constante de la biblioteca
estándar:

```rust
pub fn calcular_area_circulo(radio: f64) -> f64 {
    let pi = std::f64::consts::PI;
    pi * radio * radio
}
```

La segunda limpia un nombre: quita espacios de los extremos y pasa todo a
minúsculas con `nombre.trim().to_lowercase()`.

La tercera es deliberadamente simple, para observar qué opina Clippy de una
función que devuelve su propio argumento:

```rust
pub fn esta_activo(valor: bool) -> bool {
    valor
}
```

Y la cuarta encadena iteradores y `format!` para crear etiquetas. El código ya
viene con el formato que `rustfmt` considera correcto:

```rust
pub fn generar_etiquetas(nombres: &[&str]) -> Vec<String> {
    nombres
        .iter()
        .map(|nombre| format!("usuario:{}", normalizar_nombre(nombre)))
        .collect()
}
```

Al final hay dos pruebas unitarias, una para el área (con tolerancia, porque
compara `f64`) y otra para la normalización de nombres:

```rust
#[test]
fn normaliza_nombre_con_espacios() {
    assert_eq!(normalizar_nombre("  ANA  "), "ana");
}
```

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Aplica el formato al paquete:

```bash
cargo fmt --package formato_calidad
```

3. Revisa la calidad con Clippy:

```bash
cargo clippy -p formato_calidad
```

4. Si quieres que el compilador aplique sugerencias automáticas:

```bash
cargo fix -p formato_calidad --allow-dirty
```

5. Comprueba que todo sigue funcionando y filtra una prueba:

```bash
cargo test -p formato_calidad
cargo test -p formato_calidad calcula_area_aproximada
```

Salida esperada de la suite:

```text
running 2 tests
test tests::calcula_area_aproximada ... ok
test tests::normaliza_nombre_con_espacios ... ok

test result: ok. 2 passed; 0 failed; 0 ignored
```

Este paquete es **solo librería**: no hay `src/main.rs` ni `cargo run`.

## Errores comunes y puntos a tener en cuenta

- **Ejecutar `cargo fmt` sin `-p`.** Formatea todo el workspace; aquí conviene
  limitarlo con `--package formato_calidad`.
- **Asustarse porque `fmt` cambia archivos.** Es su trabajo: reescribe el
  formato, no la lógica.
- **Usar `cargo fix` con cambios sin guardar.** `--allow-dirty` lo permite,
  pero es mejor tener el trabajo versionado antes de cambios masivos.
- **Confundir aviso con error.** Clippy puede no mostrar avisos en este
  paquete; eso no significa que el código sea perfecto, solo que no detectó
  nada con las reglas activas.
- **Olvidar volver a probar.** Después de `fmt` o `fix`, ejecuta `cargo test`.
- **Esperar que Clippy arregle todo.** Propone mejoras; decidir si aplican
  sigue siendo tarea de quien programa.
