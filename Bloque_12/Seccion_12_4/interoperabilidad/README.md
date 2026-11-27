# Sección 12.4 — Interoperabilidad y FFI con `extern "C"`

## ¿De qué trata este paquete?

La **interoperabilidad** es la capacidad de que código Rust hable con código escrito en otro lenguaje, normalmente C. Esa frontera se llama **FFI** (*Foreign Function Interface*). El problema es que C no conoce las reglas de Rust: no hay ownership, no hay lifetimes y la representación en memoria de los tipos puede cambiar.

Este paquete no enlaza ninguna biblioteca C externa. Lo que hace es preparar un tipo con diseño compatible con C, exponer una función con ABI `extern "C"` y llamarla desde Rust seguro. Así se practica la parte conceptual de la frontera sin añadir dependencias ni `build.rs`.

## Conceptos clave

**1. `#[repr(C)]` fija el diseño en memoria.** Sin ese atributo, Rust puede reordenar o alinear los campos como quiera. Con `#[repr(C)]`, el struct sigue las reglas de C, que es lo que necesita cualquier lenguaje externo para interpretarlo.

```rust
#[repr(C)]
struct PuntoC { x: i32, y: i32 }
```

**2. `extern "C"` selecciona la convención de llamada.** Indica que la función usa la ABI de C. Puede servir para exportar una función hacia C o para declarar una función C que vas a llamar:

```rust
pub extern "C" fn f(x: i32) -> i32 { x + 1 }
```

**3. Solo tipos FFI-safe en la frontera.** Enteros de tamaño fijo, `f32`, `f64`, punteros y structs `#[repr(C)]` son adecuados. `String`, `Vec`, `&str` y los enums de Rust no lo son, porque su diseño interno no está garantizado.

**4. `Copy` simplifica el paso por valor.** `PuntoC` deriva `Copy` y `Clone`, de modo que se copia al cruzar la frontera y no hay que decidir quién libera la memoria.

**5. Validar en la frontera.** Una función `extern "C"` no debe confiar en los datos que recibe; conviene comprobar rangos y valores antes o después de la llamada, y evitar que un pánico cruce hacia C.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: paquete `interoperabilidad`, edición 2021, sin dependencias. Todo el código está en `main.rs` y no hay `extern crate`, `build.rs` ni biblioteca externa.

Primero se define el tipo compatible con C:

```rust
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct PuntoC {
    x: i32,
    y: i32,
}
```

`#[repr(C)]` garantiza el orden `x` y luego `y`. `Debug` permite imprimirlo, y `Copy`/`Clone` permiten pasarlo por valor sin mover la propiedad.

Después se expone la función con ABI de C:

```rust
pub extern "C" fn distancia_manhattan(punto: PuntoC) -> i32 {
    punto.x.abs() + punto.y.abs()
}
```

La función calcula la distancia Manhattan: suma el valor absoluto de cada coordenada. Al ser `extern "C"`, podría llamarse desde C con la firma correspondiente, pero en este programa se invoca directamente desde Rust.

La creación y el procesamiento se separan en funciones seguras:

```rust
fn crear_punto_seguro(x: i32, y: i32) -> PuntoC {
    PuntoC { x, y }
}

fn procesar_punto(punto: PuntoC) -> String {
    let distancia = distancia_manhattan(punto);
    format!("Punto ({}, {}) con distancia Manhattan {}", punto.x, punto.y, distancia)
}
```

`crear_punto_seguro` construye el valor y `procesar_punto` llama a la función externa y formatea el resultado. `main` usa `(-3, 7)`, cuyas distancias son `3` y `7`, así que el total es `10`.

No se usan `unsafe` ni `#[no_mangle]`: el programa demuestra la *forma* de una frontera FFI, pero la llamada real ocurre dentro del mismo binario Rust. Para exportar de verdad a C harían falta pasos adicionales de enlace que este paquete no incluye.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p interoperabilidad
```

Salida esperada:

```text
Punto (-3, 7) con distancia Manhattan 10
```

Para comprobar la compilación:

```bash
cargo check -p interoperabilidad
```

No hay tests ni bibliotecas del sistema que instalar. Si quieres experimentar, añade otro punto en `main` y observa cómo cambia el resultado.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `#[repr(C)]`.** El layout de Rust no es estable; sin el atributo, otro lenguaje podría leer los campos en otra posición.
- **Pasar `String` o `Vec` por la frontera.** No son FFI-safe. Usa punteros a datos con longitud explícita y acuerda quién libera la memoria.
- **No validar los valores recibidos.** `i32::MIN.abs()` desborda y entra en pánico en modo debug; una función que cruza a C debería evitar pánicos o documentarlos.
- **Confundir `extern "C"` con "ya es seguro".** Solo define la ABI; no añade comprobaciones de validez, propiedad ni concurrencia.
- **Asumir que la memoria se libera sola al cruzar idiomas.** Define claramente si el llamador o el llamado es responsable de cada asignación.
- **Ampliar la frontera innecesariamente.** Mantén pocas funciones `extern "C"`, con tipos simples y documentación de cada contrato.
