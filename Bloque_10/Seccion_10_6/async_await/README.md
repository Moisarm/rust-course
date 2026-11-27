# Sección 10.6 — Fundamentos de `async`/`await`

## ¿De qué trata este paquete?

La programación asíncrona sirve para no quedarse bloqueado esperando. En lugar de dormir un hilo entero mientras llega una respuesta, una tarea `async` puede **ceder el control** y dejar que el runtime avance otras tareas. Cuando la espera termina, la tarea continúa donde se quedó.

Este paquete introduce las dos palabras clave, `async` y `await`, usando Tokio como runtime. Primero ejecuta dos consultas **secuenciales** para que veas cómo se suman los tiempos, y después lanza una tarea aparte con `tokio::spawn` para comparar.

## Conceptos clave

**1. `async fn` devuelve un `Future`.** Llamar a una función `async` no ejecuta su cuerpo: construye un valor que representa el trabajo pendiente. Solo avanza cuando alguien lo espera o lo lanza al runtime.

```rust
async fn saludar() -> String { String::from("hola") }
let futuro = saludar();          // aún no se ejecuta
let texto = futuro.await;        // aquí sí
```

**2. `.await` cede el control, no bloquea el hilo.** Mientras la tarea espera, el runtime puede ejecutar otras tareas en ese mismo hilo. Es cooperativo: la tarea debe llegar a un punto de espera para soltar el turno.

**3. Un runtime es quien ejecuta los futuros.** Tokio aporta el *executor* y los temporizadores. Sin runtime, un `.await` no tiene quién lo haga avanzar. `#[tokio::main]` convierte `async fn main` en una `fn main` normal que arranca el runtime.

**4. `tokio::spawn` crea una tarea independiente.** El futuro se ejecuta en segundo plano y obtienes un `JoinHandle`. A diferencia de un `await` directo, aquí el trabajo sí puede solaparse con el resto.

**5. `.await` sobre un `JoinHandle` devuelve `Result`.** El `Ok` contiene el valor de la tarea; el `Err` aparece si la tarea entró en pánico o fue cancelada.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` usa edición 2024 y declara Tokio con tres features:

```toml
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
```

- `macros` habilita `#[tokio::main]` y `#[tokio::test]`.
- `rt-multi-thread` aporta el runtime con varios hilos de trabajo.
- `time` habilita `tokio::time::sleep`, `Duration` e `Instant`.

Todo el código está en `src/main.rs`.

Se importa el temporizador asíncrono, no el de `std::thread`:

```rust
use tokio::time::{sleep, Duration};
```

La primera función simula una consulta:

```rust
async fn consultar_servicio(nombre: &str, demora_ms: u64) -> String {
    println!("Iniciando consulta a {nombre}.");
    sleep(Duration::from_millis(demora_ms)).await;
    format!("Respuesta de {nombre} después de {demora_ms} ms")
}
```

El `sleep(...).await` es el punto donde la tarea suelta el turno. Al ser `async`, la función devuelve un `Future<String>` hasta que se espera.

`preparar_reporte` encadena dos consultas:

```rust
async fn preparar_reporte() -> String {
    let usuarios = consultar_servicio("usuarios", 300).await;
    let cursos = consultar_servicio("cursos", 200).await;
    format!("{usuarios}\n{cursos}")
}
```

Aquí está la clave didáctica: los `await` son **secuenciales**. `cursos` no empieza hasta que termina `usuarios`, así que el tiempo total es 300 + 200 = 500 ms. No hay concurrencia todavía.

`main` está anotado con `#[tokio::main]`, que genera el runtime y ejecuta el cuerpo:

```rust
#[tokio::main]
async fn main() {
    let reporte = preparar_reporte().await;
    println!("Reporte secuencial:");
    println!("{reporte}");
```

Después se lanza una tarea independiente:

```rust
let tarea_cache = tokio::spawn(async {
    consultar_servicio("cache", 150).await
});

let respuesta_cache = tarea_cache
    .await
    .expect("La tarea async no debería fallar.");

println!("Respuesta desde tarea: {respuesta_cache}");
```

`tokio::spawn` necesita un futuro `'static + Send`; el bloque `async` cumple porque usa un literal. El `await` sobre el handle espera el resultado y `expect` extrae el `String` del `Ok`. Aunque aquí se espera enseguida, la tarea ya corre por su cuenta y podría solaparse con otro trabajo si lo hubiera.

En total el programa tarda unos **650 ms**: 500 de la parte secuencial más 150 de la tarea de caché.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p async_await
```

El programa tarda algo más de medio segundo. Salida esperada:

```text
Iniciando consulta a usuarios.
Iniciando consulta a cursos.
Reporte secuencial:
Respuesta de usuarios después de 300 ms
Respuesta de cursos después de 200 ms
Iniciando consulta a cache.
Respuesta desde tarea: Respuesta de cache después de 150 ms
```

El orden de estas líneas es estable porque la primera parte es secuencial y la segunda se espera inmediatamente. Si añadieras más tareas con `spawn`, el orden de sus mensajes podría variar.

Puedes comprobar la compilación con `cargo check -p async_await`.

No hay tests en el paquete.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `.await`.** El `Future` no se ejecuta y el compilador avisa con `unused_must_use`. Un `async fn` sin `await` no hace nada.
- **Usar `std::thread::sleep` dentro de `async`.** Bloquea el hilo del runtime y congela otras tareas. Dentro de Tokio usa `tokio::time::sleep(...).await`.
- **Pensar que `async` es automáticamente paralelo.** Dos `await` seguidos son secuenciales. Para solapar trabajo necesitas `join!`, `spawn` u otra combinatoria.
- **`tokio::spawn` exige `'static + Send`.** No puedes mover referencias locales al futuro; clona o usa `Arc` si hace falta.
- **Las features importan.** Sin `time` no tienes `sleep`; sin `macros` no tienes `#[tokio::main]`.
