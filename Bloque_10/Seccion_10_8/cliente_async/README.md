# Sección 10.8 — Un cliente asíncrono con librería y binario

## ¿De qué trata este paquete?

Este es el ejemplo integrador del bloque: un pequeño "cliente" que envía varias peticiones a servicios simulados y recoge sus respuestas. La novedad es la **organización del código**: la lógica vive en una librería (`src/lib.rs`) y `src/main.rs` solo coordina y muestra resultados.

Es una estructura habitual en proyectos reales: la librería contiene los tipos y la lógica reutilizable; el binario es una capa fina que la usa. Las peticiones se procesan **concurrentemente** con Tokio, así que el tiempo total lo marca la más lenta, no la suma de todas.

## Conceptos clave

**1. Separar librería y binario.** Cargo detecta `src/lib.rs` y `src/main.rs` en el mismo paquete. El binario importa la librería con el nombre del paquete: `use cliente_async::...`.

**2. Modelar con structs.** `Peticion` y `Respuesta` agrupan campos con nombres claros. Derivar `Debug` facilita imprimir; `Clone` permite duplicar una petición si hace falta.

**3. Función `async` que simula E/S.** `enviar_peticion` espera con `sleep(...).await`, igual que una llamada de red real. El resto del programa no se bloquea mientras espera.

**4. Lanzar un lote de tareas.** `procesar_peticiones` recorre el vector, hace `tokio::spawn` de cada envío y guarda los handles. Todas las peticiones quedan en vuelo a la vez.

**5. Recoger resultados con tolerancia a fallos.** Cada `handle.await` devuelve `Result`; con `match` se añade la respuesta al vector o se informa del error por `stderr`.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `cliente_async`, edición 2024 y Tokio con las features del bloque:

```toml
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
```

No hay sección `[lib]` ni `[[bin]]`: Cargo infiere ambos objetivos por la presencia de `src/lib.rs` y `src/main.rs`.

La librería define los dos modelos, con campos `pub` para que `main` los lea:

```rust
#[derive(Debug, Clone)]
pub struct Peticion {
    pub servicio: String,
    pub demora_ms: u64,
}
```

`Respuesta` es análoga, con `servicio: String` y `mensaje: String`, y también deriva `Debug`. `Peticion` describe **qué** pedir y cuánto tardará; `Respuesta`, **qué** se obtuvo.

El envío simulado es una función `async`:

```rust
pub async fn enviar_peticion(peticion: Peticion) -> Respuesta {
    println!("Enviando petición a {}", peticion.servicio);
    sleep(Duration::from_millis(peticion.demora_ms)).await;
    Respuesta {
        servicio: peticion.servicio,
        mensaje: format!("Respuesta recibida después de {} ms", peticion.demora_ms),
    }
}
```

Recibe la petición por valor, imprime el servicio, espera y construye la respuesta. El `await` cede el turno al runtime mientras dura la espera.

`procesar_peticiones` es el coordinador: lanza todas las tareas y luego las espera.

```rust
pub async fn procesar_peticiones(peticiones: Vec<Peticion>) -> Vec<Respuesta> {
    let mut handles = Vec::new();

    for peticion in peticiones {
        handles.push(tokio::spawn(enviar_peticion(peticion)));
    }

    let mut respuestas = Vec::new();

    for handle in handles {
        match handle.await {
            Ok(respuesta) => respuestas.push(respuesta),
            Err(error) => eprintln!("Una tarea falló: {error}"),
        }
    }

    respuestas
}
```

El bucle lanza **todas** las tareas antes de esperar ninguna, así las demoras se solapan. El `await` del primer handle (400 ms) da tiempo a que terminen los otros dos. El vector conserva el orden de entrada, no el de finalización; si una tarea falla, se avisa y se sigue.

`crear_peticiones_demo` fabrica tres peticiones: `usuarios` con 400 ms, `pagos` con 250 ms y `notificaciones` con 150 ms.

En `src/main.rs`, `#[tokio::main]` arranca el runtime y la capa de coordinación queda mínima:

```rust
let respuestas = procesar_peticiones(peticiones).await;

println!("Respuestas recibidas:");
for respuesta in respuestas {
    println!("{} -> {}", respuesta.servicio, respuesta.mensaje);
}
```

La línea `use cliente_async::{crear_peticiones_demo, procesar_peticiones};` conecta binario y librería. Toda la lógica vive en la librería, lo que facilita testearla o reutilizarla.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p cliente_async
```

El programa tarda unos **0,4 segundos**, no 0,8, porque las tres peticiones se solapan. Salida esperada (el orden de los "Enviando" puede variar):

```text
Procesando 3 peticiones.
Enviando petición a usuarios
Enviando petición a pagos
Enviando petición a notificaciones
Respuestas recibidas:
usuarios -> Respuesta recibida después de 400 ms
pagos -> Respuesta recibida después de 250 ms
notificaciones -> Respuesta recibida después de 150 ms
```

Las respuestas salen en el orden de entrada porque los handles se esperan en ese orden. Los mensajes "Enviando" dependen de cuándo el runtime da turno a cada tarea.

Puedes comprobar ambos objetivos con `cargo check -p cliente_async`. No hay tests, pero `cargo test -p cliente_async` los compilaría sin ejecutar casos.

## Errores comunes y puntos a tener en cuenta

- **Olvidar que hay dos objetivos.** Un error en `lib.rs` afecta también al binario; revisa la ruta que indica el compilador.
- **Esperar cada petición dentro del bucle.** Si haces `enviar_peticion(...).await` en lugar de `spawn`, pierdes la concurrencia y tardas ~800 ms.
- **Confundir orden de finalización con orden del vector.** Se devuelven en el orden de los handles, aunque terminen antes las de menor demora.
- **`tokio::spawn` exige `'static + Send`.** Aquí funciona porque `Peticion` es propiedad del futuro y sus campos son `String`/`u64`.
- **Tragarse los errores.** El `eprintln!` informa, pero no devuelve el fallo al llamador. En producción quizá quieras un `Result` agregado.
- **No mezclar `std::thread::sleep` con Tokio.** Bloquearía el runtime; usa `tokio::time::sleep`.
