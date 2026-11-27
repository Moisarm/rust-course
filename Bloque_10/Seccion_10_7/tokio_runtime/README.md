# Sección 10.7 — Runtimes async y tareas concurrentes con Tokio

## ¿De qué trata este paquete?

En la sección anterior viste que dos `await` seguidos se ejecutan uno tras otro. Pero la gracia de la asincronía es poder lanzar varias tareas y que avancen **a la vez**, sin crear un hilo por tarea. De eso se encarga el *runtime*: un motor que mantiene muchas tareas en vuelo y las va despertando cuando están listas.

Este paquete lanza tres tareas con `tokio::spawn` y mide el tiempo total. La comparación es contundente: tres esperas de 500, 300 y 100 ms terminan en unos **500 ms**, no en 900, porque se solapan. Además, las tres tareas se ejecutan sobre el runtime multihilo de Tokio.

## Conceptos clave

**1. Runtime = ejecutor + recursos.** Tokio aporta el *executor* que sondea los futuros, un temporizador y un pool de hilos. `#[tokio::main]` lo arranca por ti.

**2. `tokio::spawn` no espera.** Lanza la tarea y devuelve un `JoinHandle` inmediatamente. Las tareas empiezan a correr cuando el runtime les da turno, típicamente en cuanto `main` hace `await`.

**3. Concurrencia estructurada por *handles*.** Cada `JoinHandle` identifica una tarea. Si no lo esperas, la tarea puede seguir viva hasta que termine o se cancele al cerrar el runtime.

**4. `await` sobre varios handles en secuencia no serializa las tareas.** Las tres ya están lanzadas; esperar primero a la más lenta solo significa que las otras dos ya habrán acabado.

**5. `Instant::now()` y `elapsed()`.** Tokio ofrece su propio reloj asíncrono. Medir el tiempo total permite comprobar que hubo solapamiento real.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `tokio_runtime`, edición 2024, con las mismas features que el paquete anterior:

```toml
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
```

`macros` permite `#[tokio::main]`, `rt-multi-thread` habilita el runtime con varios hilos y `time` proporciona `sleep`, `Duration` e `Instant`.

Todo el código está en `src/main.rs`.

La tarea simulada recibe un nombre `'static` y una demora:

```rust
async fn consultar(nombre: &'static str, demora_ms: u64) -> String {
    println!("Iniciando tarea {nombre}");
    sleep(Duration::from_millis(demora_ms)).await;
    format!("{nombre} terminó en {demora_ms} ms")
}
```

El `&'static str` no es casual: `tokio::spawn` exige futuros `'static`, y los literales que se pasan (`"usuarios"`, etc.) lo son.

`main` toma el tiempo de inicio y lanza las tres tareas **antes de esperar ninguna**:

```rust
let inicio = Instant::now();

let usuarios = tokio::spawn(consultar("usuarios", 500));
let pagos = tokio::spawn(consultar("pagos", 300));
let inventario = tokio::spawn(consultar("inventario", 100));
```

Aquí está el solapamiento: los tres futuros quedan registrados en el runtime casi al mismo tiempo. Mientras `usuarios` duerme 500 ms, `pagos` e `inventario` también avanzan.

Luego se recogen los resultados en orden:

```rust
let resultado_usuarios = usuarios.await.expect("La tarea usuarios no debería fallar.");
let resultado_pagos = pagos.await.expect("La tarea pagos no debería fallar.");
let resultado_inventario = inventario
    .await
    .expect("La tarea inventario no debería fallar.");
```

El primer `await` bloquea lógicamente hasta que `usuarios` termina (unos 500 ms). Para entonces `pagos` (300 ms) e `inventario` (100 ms) ya acabaron, así que sus `await` retornan casi al instante. Esto explica por qué el total ronda los 500 ms.

Finalmente se imprimen los resultados y el tiempo medido:

```rust
println!("{resultado_usuarios}");
println!("{resultado_pagos}");
println!("{resultado_inventario}");
println!("Tiempo total aproximado: {:?}", inicio.elapsed());
```

Las líneas de resultado salen siempre en el orden usuarios, pagos, inventario, porque así se escribieron los `println!`. Lo que puede variar es el orden de los mensajes `Iniciando tarea ...`: dependen de cuándo el runtime da turno a cada tarea.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p tokio_runtime
```

El programa tarda alrededor de medio segundo. Salida esperada (el orden de los "Iniciando" puede variar):

```text
Iniciando tarea usuarios
Iniciando tarea pagos
Iniciando tarea inventario
usuarios terminó en 500 ms
pagos terminó en 300 ms
inventario terminó en 100 ms
Tiempo total aproximado: 500.123456ms
```

El tiempo exacto cambia en cada ejecución y suele ser algo mayor que 500 ms por el coste de arranque. Lo importante es que esté cerca de 500 y no de 900.

Si quieres comparar, cambia los `await` por ejecución secuencial (o prueba a no lanzar las tareas con `spawn`) y verás el total subir a ~900 ms. Para solo compilar:

```bash
cargo check -p tokio_runtime
```

No hay tests en el paquete.

## Errores comunes y puntos a tener en cuenta

- **Lanzar y no esperar.** Si descartas los `JoinHandle`, las tareas pueden no completarse antes de que `main` termine y se pierdan sus resultados.
- **Creer que `spawn` garantiza orden.** El orden de inicio y de finalización depende del runtime y de las demoras, no del orden de las llamadas.
- **Usar `std::time::Instant` mezclado con `tokio::time`.** Aquí se importa `Instant` de Tokio, que es el coherente con el reloj del runtime.
- **Bloquear el runtime.** Un `std::thread::sleep` o un cálculo muy largo dentro de una tarea impide que las demás avancen en ese hilo.
- **Confundir concurrencia con paralelismo.** Con `rt-multi-thread` puede haber paralelismo, pero el objetivo del ejemplo es el solapamiento de esperas.
- **Futuros no `'static`.** `tokio::spawn` rechaza préstamos locales; por eso `consultar` usa `&'static str`.
- **El tiempo total no es la suma.** Si obtienes ~900 ms, probablemente estás esperando cada tarea antes de lanzar la siguiente.
