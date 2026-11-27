# Sección 12.3 — Introducción a `unsafe` Rust

## ¿De qué trata este paquete?

Rust es seguro por defecto: el compilador revisa propiedad, préstamos y tiempos de vida. Sin embargo, hay operaciones que el compilador no puede verificar, como desreferenciar un puntero crudo. Para esos casos existe `unsafe`, que **no desactiva las reglas de Rust**: solo habilita un conjunto reducido de operaciones extra y traslada al programador la responsabilidad de cumplir sus condiciones.

El paquete muestra dos usos pequeños y controlados: leer un `i32` a través de un `*const i32` y usar `std::ptr::swap` para intercambiar el primer y el último elemento de un arreglo. La idea central es encerrar lo inseguro en funciones cuya API exterior siga siendo segura.

## Conceptos clave

**1. Punteros crudos (`*const T` y `*mut T`).** No tienen garantías de validez ni de tiempo de vida. Crearlos es seguro; desreferenciarlos requiere `unsafe`:

```rust
let x = 42;
let p: *const i32 = &x;
let valor = unsafe { *p };
```

**2. `unsafe` no apaga el borrow checker.** Dentro de un bloque `unsafe` siguen aplicándose las reglas de propiedad y préstamos. Lo que se permite es, entre otras cosas, desreferenciar punteros crudos, llamar funciones `unsafe`, acceder a `static mut` o implementar traits `unsafe`.

**3. Bloque inseguro, API segura.** El patrón recomendado es aislar la operación peligrosa en un bloque mínimo y ofrecer una función normal que garantice las precondiciones:

```rust
fn primero(datos: &[i32]) -> Option<i32> {
    datos.first().copied() // versión segura, sin unsafe
}
```

**4. Precondiciones que el compilador no comprueba.** Un `*const T` debe apuntar a memoria válida y alineada; un `*mut T` no debe tener aliasing indebido. Si se incumplen, el resultado es comportamiento indefinido, no un error de compilación.

**5. `unsafe` es una herramienta puntual, no un modo de programar.** Cuanto más pequeño sea el bloque y más clara su justificación, más fácil será auditarlo.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `unsafe_intro`, edición 2021, sin dependencias. `main.rs` contiene dos funciones y un `main`.

La primera convierte una referencia segura en un puntero crudo y lo desreferencia dentro de `unsafe`:

```rust
fn leer_desde_raw_pointer(valor: &i32) -> i32 {
    let puntero: *const i32 = valor as *const i32;

    unsafe {
        *puntero
    }
}
```

La conversión `valor as *const i32` es segura. La lectura `*puntero` es la parte que exige `unsafe`, porque el compilador ya no puede comprobar que el puntero siga siendo válido. Aquí la función recibe una referencia viva y no la guarda, así que la precondición se cumple; aun así, esta función podría escribirse sin `unsafe` simplemente devolviendo `*valor`, y ese es un buen recordatorio de que no conviene usar `unsafe` si no aporta nada.

La segunda función intercambia los extremos de un slice mutable:

```rust
fn intercambiar_extremos(datos: &mut [i32]) {
    if datos.len() < 2 {
        return;
    }

    let longitud = datos.len();
    let ptr = datos.as_mut_ptr();

    unsafe {
        let primero = ptr;
        let ultimo = ptr.add(longitud - 1);

        std::ptr::swap(primero, ultimo);
    }
}
```

La comprobación `datos.len() < 2` garantiza que existen al menos dos elementos. `as_mut_ptr()` obtiene un `*mut i32` al inicio; `ptr.add(longitud - 1)` calcula la dirección del último elemento dentro del mismo bloque. `std::ptr::swap` intercambia los valores apuntados. Si se eliminara la comprobación de longitud, `longitud - 1` podría desbordar y `add` apuntaría fuera del slice: sería comportamiento indefinido.

En `main` se prueba todo con datos concretos:

```rust
let numero = 42;
let leido = leer_desde_raw_pointer(&numero);
println!("Valor leído desde raw pointer: {leido}");

let mut datos = [10, 20, 30, 40];
intercambiar_extremos(&mut datos);
```

El arreglo pasa de `[10, 20, 30, 40]` a `[40, 20, 30, 10]`.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p unsafe_intro
```

Salida esperada:

```text
Valor leído desde raw pointer: 42
Antes de intercambiar: [10, 20, 30, 40]
Después de intercambiar: [40, 20, 30, 10]
```

Para comprobar la compilación:

```bash
cargo check -p unsafe_intro
```

No hay tests. Como práctica, intenta quitar el `if datos.len() < 2` y ejecutar con un slice vacío: el compilador no lo impedirá, y ahí está el peligro de `unsafe`. Herramientas como Miri ayudan a detectar este tipo de errores, aunque no forman parte del paquete.

## Errores comunes y puntos a tener en cuenta

- **Ampliar el bloque `unsafe` más de lo necesario.** Solo la operación que lo requiere debe estar dentro; el resto puede quedar en código seguro.
- **Creer que `unsafe` elimina las comprobaciones de préstamos.** No las elimina; únicamente habilita operaciones adicionales.
- **Desreferenciar punteros nulos o colgantes.** Un `*const T` no garantiza que la memoria siga viva. Nunca lo devuelvas desde una función si apunta a un local.
- **No respetar el aliasing de `&mut`.** Mientras exista una referencia mutable, no debe crearse otra referencia (ni mutaciones) que se solapen. `unsafe` no autoriza a romper esa regla.
- **Calcular índices sin comprobar límites.** `ptr.add(n)` exige que el resultado quede dentro del mismo bloque de memoria; un offset fuera de rango es UB.
- **Abusar de `unsafe` por comodidad.** Si el código seguro expresa lo mismo, es preferible. Documenta siempre la precondición que justifica cada bloque.
