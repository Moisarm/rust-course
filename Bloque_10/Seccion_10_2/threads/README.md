# Sección 10.2 — Hilos con `spawn` y `join`

## ¿De qué trata este paquete?

Un **hilo** (*thread*) es una unidad de ejecución que comparte memoria con el resto del programa. Crear hilos permite repartir trabajo: en lugar de sumar tres lotes uno detrás de otro, cada lote puede procesarse en paralelo. Este paquete muestra el ciclo de vida básico de un hilo en Rust: se crea con `thread::spawn`, se le pasa trabajo con `move` y se recoge su resultado con `join`.

Es el ejemplo más directo de concurrencia: sin canales, sin mutex, solo hilos independientes cuyos resultados se combinan al final.

## Conceptos clave

**1. `thread::spawn` devuelve un `JoinHandle`.** El handle representa el hilo en ejecución y permite esperar su final. El hilo empieza a correr en cuanto se llama a `spawn`, no cuando haces `join`.

```rust
let handle = std::thread::spawn(|| 21 * 2);
let resultado = handle.join().unwrap(); // 42
```

**2. Cierres `move`.** El cierre que recibe `spawn` suele necesitar `move` para llevarse los datos al hilo. Sin `move`, el compilador no puede garantizar que los datos vivan lo suficiente.

**3. `join` bloquea y devuelve `Result`.** `join` espera a que el hilo termine. Devuelve `Ok(valor)` con lo que retornó el cierre, o `Err` si el hilo entró en pánico. Hay que llamarlo antes de usar el resultado.

**4. Trabajo dividido en lotes.** Dividir los datos en grupos independientes evita compartir estado y elimina la necesidad de sincronización. Es la forma más sencilla de paralelizar.

**5. El orden no está garantizado.** Los hilos se ejecutan cuando el planificador quiere. Solo el resultado agregado es determinista, no la secuencia de mensajes.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `threads`, edición 2021, sin dependencias externas. Solo se usa `std::thread`. Todo el código está en `src/main.rs`: la función `procesar_lote` y el `main` que crea y espera los hilos.

La función `procesar_lote` recibe un identificador y un `Vec<i32>` **por valor** (es su dueño), imprime lo que recibió y devuelve la suma:

```rust
fn procesar_lote(id: usize, valores: Vec<i32>) -> i32 {
    println!("Worker {id} recibió {valores:?}");
    let subtotal: i32 = valores.iter().sum();
    println!("Worker {id} terminó con subtotal {subtotal}");
    subtotal
}
```

En `main` se define la colección de lotes y un vector para guardar los handles:

```rust
let lotes = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
let mut handles = Vec::new();
```

El bucle consume los lotes con `into_iter()` y enumera cada uno. `id = indice + 1` produce los identificadores 1, 2 y 3:

```rust
for (indice, lote) in lotes.into_iter().enumerate() {
    let id = indice + 1;
    let handle = thread::spawn(move || procesar_lote(id, lote));
    handles.push(handle);
}
```

Aquí ocurren dos cosas a la vez. `into_iter()` mueve cada `Vec<i32>` fuera de `lotes`, y `move` mete ese lote y el `id` (que es `Copy`) dentro del cierre. Así cada hilo es dueño de su lote: no hay datos compartidos ni bloqueos.

Luego se recogen los resultados en el mismo orden en que se lanzaron:

```rust
let mut total = 0;
for handle in handles {
    let subtotal = handle.join().expect("El worker no debería fallar.");
    total += subtotal;
}
println!("Total calculado por todos los workers: {total}");
```

`join()` bloquea hasta que el worker correspondiente termina. El primer `join` podría esperar aunque los otros dos ya hayan acabado; eso no es un problema, solo significa que se recogen en orden. La suma total es `6 + 15 + 24 = 45`.

Fíjate en que no se comparte ningún contador: cada hilo calcula su subtotal y `main` los suma. Esa es la estrategia más segura y la que menos fricción tiene con el compilador.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p threads
```

Salida esperada, aproximadamente (el orden de los mensajes de los workers puede variar):

```text
Worker 1 recibió [1, 2, 3]
Worker 2 recibió [4, 5, 6]
Worker 3 recibió [7, 8, 9]
Worker 1 terminó con subtotal 6
Worker 2 terminó con subtotal 15
Worker 3 terminó con subtotal 24
Total calculado por todos los workers: 45
```

Los pares "recibió/terminó" de cada worker sí aparecen juntos y en orden, porque un mismo hilo imprime ambas líneas. Lo que puede cambiar es la intercalación entre workers distintos, y que un worker termine antes de que otro empiece.

Para verificar la compilación sin ejecutar:

```bash
cargo check -p threads
```

El paquete no incluye tests.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `move`.** Sin `move`, el cierre intenta tomar prestado `lote`, que muere al final de la iteración. El compilador lo rechaza con un error de lifetime.
- **Usar `lotes` después del bucle.** `into_iter()` consume el vector. Si necesitas conservarlo, itera con `&lotes` y clona lo necesario, o usa `iter()`.
- **No puedes reutilizar un `JoinHandle`.** `join` consume el handle (`self`), así que solo se llama una vez.
- **`join` no cancela nada.** Si un hilo tarda, esperas. Rust no tiene cancelación de hilos en la biblioteca estándar.
- **Un pánico en un worker no detiene a los demás.** El `expect` convierte el `Err` en pánico en el hilo que hace `join`, pero los otros handles ya lanzados siguen su curso hasta que se unan o se descarten.
- **Más hilos no siempre es mejor.** Con tres lotes triviales el coste de crear hilos supera la ganancia; el ejemplo es didáctico, no un benchmark.
