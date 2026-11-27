# Sección 10.1 — Concurrencia segura con `thread::scope`

## ¿De qué trata este paquete?

Cuando dos partes de un programa trabajan "a la vez" decimos que hay concurrencia. El problema clásico es que ambas partes toquen los mismos datos y se pisen entre sí: eso es una **condición de carrera**. Lenguajes como Rust atacan el problema desde el compilador: si el código concurrente no respeta las reglas de propiedad y préstamo, ni siquiera compila.

Este paquete lo demuestra con `std::thread::scope`: lanza dos hilos que leen dos mitades de un mismo `Vec` **prestadas**, sin copiarlas ni usar `Arc`, y luego recoge sus resultados.

## Conceptos clave

**1. Concurrencia vs. paralelismo.** Concurrencia es organizar varias tareas que avanzan intercaladas; paralelismo es ejecutarlas físicamente al mismo tiempo. `thread::spawn` pide al sistema operativo hilos reales, así que aquí hay paralelismo (cuando hay varios núcleos).

**2. Propiedad (`ownership`) también en hilos.** Un `move` transfiere el dato al hilo; una referencia prestada debe vivir al menos lo que el hilo. Rust revisa esto en compilación.

```rust
let texto = String::from("hola");
let handle = std::thread::spawn(move || println!("{texto}"));
handle.join().unwrap();
```

**3. `thread::scope` y préstamos no estáticos.** `spawn` normal exige `'static`. Dentro de un `scope`, los hilos pueden tomar prestados datos locales porque el scope **espera a que todos terminen** antes de salir. Es la alternativa segura a `Arc` cuando solo necesitas leer.

**4. `join` devuelve el resultado del hilo.** Cada `JoinHandle` produce un `Result` con el valor que retornó el cierre; si el hilo entró en pánico, se obtiene un `Err`.

**5. `split_at` para repartir sin solaparse.** Divide un slice en dos slices disjuntos, lo que permite dar una mitad a cada hilo sin que dos hilos muten la misma región.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: nombre `concurrencia_segura`, edición 2021 y sin dependencias (todo viene en la biblioteca estándar). Todo el código está en `src/main.rs`, dentro de la función `main` y la función auxiliar `sumar_parte`.

La función auxiliar recibe un nombre y un slice, suma y lo informa:

```rust
fn sumar_parte(nombre: &str, datos: &[i32]) -> i32 {
    let suma: i32 = datos.iter().sum();
    println!("{nombre} procesó {datos:?} y obtuvo {suma}");
    suma
}
```

En `main` se preparan los datos y se parten por la mitad:

```rust
let datos = vec![10, 20, 30, 40, 50, 60];
let mitad = datos.len() / 2;
let (izquierda, derecha) = datos.split_at(mitad);
```

`mitad` vale `3`, así que `izquierda` es `[10, 20, 30]` y `derecha` es `[40, 50, 60]`. Como son slices prestados de `datos`, no se copia nada.

Después llega la parte importante: un `thread::scope` que lanza dos hilos con `scope.spawn` y captura las referencias `izquierda` y `derecha` sin `move`:

```rust
thread::scope(|scope| {
    let tarea_izquierda = scope.spawn(|| sumar_parte("Thread A", izquierda));
    let tarea_derecha = scope.spawn(|| sumar_parte("Thread B", derecha));

    let total_izquierda = tarea_izquierda.join().expect("Thread A no debería fallar.");
    let total_derecha = tarea_derecha.join().expect("Thread B no debería fallar.");

    println!("Suma total concurrente: {}", total_izquierda + total_derecha);
});
```

Los `join()` están **dentro** del cierre del scope: primero se pide el resultado de A y luego el de B. Aunque B termine antes, su valor queda esperando en el `JoinHandle`. Al cerrarse el scope, Rust garantiza que no queda ningún hilo vivo, y por eso el préstamo de `datos` es válido.

Finalmente, fuera del scope, `main` vuelve a imprimir el vector original. Esto confirma que los hilos solo lo leyeron y que la propiedad sigue en `main`:

```rust
println!("Datos originales disponibles después del scope: {datos:?}");
```

El flujo completo es: partir → prestar cada mitad a un hilo → esperar ambos → sumar subtotales → recuperar el vector intacto.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p concurrencia_segura
```

La salida esperada es similar a esta (el orden entre "Thread A" y "Thread B" puede variar):

```text
Thread A procesó [10, 20, 30] y obtuvo 60
Thread B procesó [40, 50, 60] y obtuvo 150
Suma total concurrente: 210
Datos originales disponibles después del scope: [10, 20, 30, 40, 50, 60]
```

Para comprobar que compila sin ejecutar:

```bash
cargo check -p concurrencia_segura
```

No hay tests en el paquete. Como ejercicio, prueba a cambiar `scope.spawn` por `thread::spawn`: el compilador rechazará las referencias no `'static`, que es justamente la seguridad que aporta el scope.

## Errores comunes y puntos a tener en cuenta

- **`thread::spawn` dentro del scope también existe**, pero `scope.spawn` es el que permite préstamos no estáticos. Si mezclas conceptos, revisa cuál estás usando.
- **No salgas del scope sin hacer `join`** si necesitas los valores: los handles se descartan y pierdes los subtotales (el scope igual espera a los hilos).
- **`expect` no evita el pánico del otro hilo**, solo convierte el `Err` del `join` en un mensaje claro. Si un hilo entra en pánico, `join` devuelve `Err`.
- **El orden de los `println!` no está garantizado.** Los hilos corren en paralelo; la suma final sí es determinista.
- **No hace falta `Arc` aquí** porque solo se lee. `Arc` aparece cuando varios hilos necesitan *poseer* y *modificar* el mismo dato (ver Sección 10.4).
- Recuerda que `split_at` produce slices **disjuntos**: si dos hilos escribieran en la misma región, el compilador lo impediría con `&mut`.
