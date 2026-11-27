# Sección 10.4 — Estado compartido con `Arc` y `Mutex`

## ¿De qué trata este paquete?

A veces varios hilos no solo producen resultados, sino que deben **modificar el mismo dato**: un contador global, una lista de tareas, un caché. Compartir memoria mutable es la fuente clásica de condiciones de carrera, así que Rust obliga a hacerlo de forma explícita y segura.

Este paquete combina dos piezas: `Arc`, que permite que varios hilos sean dueños del mismo dato, y `Mutex`, que garantiza que solo uno lo toque a la vez. Cinco hilos incrementan un contador protegido y el resultado final siempre es el mismo.

## Conceptos clave

**1. `Arc<T>`: propiedad compartida entre hilos.** *Atomic Reference Counted* es un puntero con contador de referencias atómico. `Arc::clone` **no copia el dato**, solo incrementa el contador. Cuando la última copia muere, el dato se libera. A diferencia de `Rc`, es seguro entre hilos.

```rust
let dato = std::sync::Arc::new(vec![1, 2]);
let copia = std::sync::Arc::clone(&dato);
```

**2. `Mutex<T>`: exclusión mutua.** Solo el hilo que consigue el candado puede acceder al valor. Los demás esperan. `lock()` devuelve un `MutexGuard`, que libera el candado automáticamente al salir de su ámbito.

```rust
let m = std::sync::Mutex::new(0);
*m.lock().unwrap() += 1;
```

**3. La combinación `Arc<Mutex<T>>`.** `Arc` resuelve "quién es dueño"; `Mutex` resuelve "quién puede modificar ahora". Es el patrón estándar para estado mutable compartido.

**4. El guard define la sección crítica.** Mientras el `MutexGuard` vive, el candado está tomado. Si lo retienes demasiado tiempo, bloqueas a los demás hilos.

**5. Envenenamiento (*poisoning*).** Si un hilo entra en pánico mientras tiene el candado, el mutex queda "envenenado" y los siguientes `lock()` devuelven `Err`. Por eso se usa `expect` con un mensaje explicativo.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `estado_compartido`, edición 2021, sin dependencias externas. Todo el código está en `src/main.rs`.

`main` crea el estado compartido y el vector de handles:

```rust
let contador = Arc::new(Mutex::new(0));
let mut handles = Vec::new();
```

El tipo exacto es `Arc<Mutex<i32>>`: el `0` se infiere como `i32`.

El bucle lanza cinco hilos. Antes de cada `spawn` se clona el `Arc`, y el clon se mueve al hilo:

```rust
for id in 1..=5 {
    let contador_compartido = Arc::clone(&contador);

    let handle = thread::spawn(move || {
        for _ in 0..3 {
            let mut valor = contador_compartido
                .lock()
                .expect("El mutex no debería estar contaminado.");

            *valor += 1;
            println!("Thread {id} incrementó el contador a {valor}");
        }
    });

    handles.push(handle);
}
```

Cada hilo repite tres veces el mismo ritual: `lock()` para entrar en la sección crítica, `*valor += 1` para modificar el `i32` a través del guard, e imprimir el valor actual. El guard `valor` se libera al final de cada iteración del `for` interno, justo después del `println!`. Eso permite que otro hilo entre.

Observa que `println!("... {valor}")` imprime el número, no la dirección: `MutexGuard` reenvía la implementación de `Display` al valor interno.

Después de lanzar los hilos, `main` los espera uno por uno:

```rust
for handle in handles {
    handle.join().expect("El thread no debería fallar.");
}
```

Y finalmente toma el candado una última vez para leer el total:

```rust
let resultado = contador.lock().expect("El mutex debería poder bloquearse.");
println!("Valor final del contador: {resultado}");
```

El resultado es determinista: `5 hilos × 3 incrementos = 15`. Lo que **no** es determinista es qué hilo imprime cada valor. Como el incremento y el `println!` ocurren dentro del mismo candado, los valores impresos siempre aparecen en orden creciente (1, 2, 3, …, 15), pero el `Thread id` asociado a cada uno cambia de una ejecución a otra.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p estado_compartido
```

Salida esperada (resumida; el reparto de líneas entre hilos varía):

```text
Thread 1 incrementó el contador a 1
Thread 3 incrementó el contador a 2
Thread 3 incrementó el contador a 3
Thread 5 incrementó el contador a 4
...
Thread 2 incrementó el contador a 15
Valor final del contador: 15
```

Siempre verás 15 líneas de incremento con valores del 1 al 15, y al final `Valor final del contador: 15`. El orden de los `Thread id` puede cambiar en cada ejecución.

Para comprobar la compilación:

```bash
cargo check -p estado_compartido
```

No hay tests en este paquete.

## Errores comunes y puntos a tener en cuenta

- **No retengas el guard más de lo necesario.** Si haces trabajo lento con el candado tomado, serializas todo y pierdes el beneficio de los hilos. Suelta el guard cuanto antes; puedes usar un bloque `{ ... }` para delimitar la sección crítica.
- **Evita bloquear dos mutex en distinto orden.** Es la receta clásica del *deadlock*: cada hilo espera el candado que tiene el otro.
- **`Arc` no da mutabilidad por sí solo.** Necesitas `Mutex` (o `RwLock`) para modificar. `Arc<i32>` compartido solo permite leer.
- **`lock()` puede fallar por envenenamiento.** No es habitual, pero si otro hilo entró en pánico con el candado tomado, obtendrás un `Err`. Aquí `expect` lo convierte en un mensaje claro.
- **El contador final no depende del orden.** Por eso este patrón es seguro: el candado evita incrementos perdidos.
- **No uses `Rc<RefCell<T>>` entre hilos.** No implementa `Send`; el compilador te lo impedirá. Para concurrencia, `Arc<Mutex<T>>`.
