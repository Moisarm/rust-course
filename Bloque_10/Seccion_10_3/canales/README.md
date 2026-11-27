# Sección 10.3 — Comunicación entre hilos con canales

## ¿De qué trata este paquete?

Cuando varios hilos producen resultados, hay que llevarlos de vuelta a alguien que los coordine. Una forma de hacerlo sin compartir memoria es un **canal**: una tubería por la que los hilos envían mensajes y un receptor los va leyendo en orden de llegada.

Este paquete usa `std::sync::mpsc` (*multiple producer, single consumer*): varios hilos escriben, uno solo lee. Además, cada worker duerme un tiempo distinto para que veas cómo los mensajes llegan escalonados y cómo el receptor termina solo cuando ya no quedan transmisores.

## Conceptos clave

**1. `mpsc::channel` crea un par `(tx, rx)`.** `tx` es el transmisor (*sender*) y `rx` el receptor (*receiver*). Solo puede existir un receptor, pero se pueden clonar transmisores.

```rust
let (tx, rx) = std::sync::mpsc::channel();
std::thread::spawn(move || tx.send("hola").unwrap());
println!("{}", rx.recv().unwrap());
```

**2. `send` transfiere propiedad del mensaje.** Al enviar un `String`, el hilo emisor se deshace de él; el receptor pasa a ser su dueño. Eso encaja perfecto con Rust y evita compartir memoria.

**3. Clonar el transmisor para cada productor.** Cada hilo recibe su propio `tx` clonado. Todos escriben en el mismo canal y sus mensajes se encolan.

**4. `drop(tx)` cierra el extremo de escritura.** Mientras exista algún transmisor vivo, el receptor puede seguir esperando. Al soltar el original y los clones, el iterador de `rx` termina.

**5. `for mensaje in rx` consume hasta el cierre.** Es la forma idiomática de leer un canal: bloquea cuando está vacío y sale del bucle cuando todos los emisores se han ido.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` corresponde al paquete `canales`, edición 2021, sin dependencias. Se importan `mpsc`, `thread` y `Duration`. Todo el código está en `src/main.rs`.

`main` empieza creando el canal:

```rust
let (tx, rx) = mpsc::channel();
```

Después lanza tres workers. En cada iteración clona el transmisor y mueve la copia al hilo:

```rust
for id in 1..=3 {
    let tx_worker = tx.clone();

    thread::spawn(move || {
        let mensaje = format!("Worker {id} terminó su tarea.");
        thread::sleep(Duration::from_millis(200 * id));

        tx_worker
            .send(mensaje)
            .expect("El receptor debería seguir disponible.");
    });
}
```

Cada hilo construye su mensaje **antes** de dormir (aunque eso no cambia el resultado), espera `200 * id` milisegundos (200, 400 y 600) y envía. El `sleep` simula trabajo real. `send` devuelve `Result`: falla solo si el receptor ya se cerró, algo que aquí no ocurre.

El `drop(tx)` es clave:

```rust
drop(tx);
```

El transmisor original ya no se necesita. Si no se soltara, el canal tendría un emisor vivo para siempre y el bucle de lectura nunca terminaría. Al soltarlo, solo quedan los clones de los workers; cuando cada uno termina, su clon se destruye.

La lectura se hace con un `for` sobre el receptor:

```rust
for mensaje in rx {
    println!("Mensaje recibido: {mensaje}");
}
println!("Todos los mensajes fueron recibidos.");
```

El iterador bloquea en cada `next()` hasta que llega un mensaje o se cierran todos los transmisores. Por eso el programa espera los 600 ms del worker 3 antes de imprimir la línea final.

Como las demoras son crecientes (200 < 400 < 600), en la práctica los mensajes llegan en orden 1, 2, 3. Pero eso es una consecuencia de los tiempos elegidos, no una garantía del canal: si cambias las demoras, el orden de llegada cambia.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p canales
```

El programa tarda alrededor de **0,6 segundos** por los `sleep`. Salida esperada:

```text
Mensaje recibido: Worker 1 terminó su tarea.
Mensaje recibido: Worker 2 terminó su tarea.
Mensaje recibido: Worker 3 terminó su tarea.
Todos los mensajes fueron recibidos.
```

Aunque con estas demoras el orden es estable, no lo tomes como regla general: con hilos, el orden de llegada depende del planificador y de los tiempos. Lo único garantizado es que se reciben los tres mensajes y que el bucle acaba al cerrarse el canal.

Para comprobar la compilación:

```bash
cargo check -p canales
```

El paquete no trae tests.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `drop(tx)`.** El `for mensaje in rx` se queda esperando para siempre porque el canal nunca se cierra. Es el fallo más típico con `mpsc`.
- **Mover `tx` en lugar de clonarlo.** Si usas `move` con `tx` directamente en el primer hilo, los siguientes no pueden usarlo. De ahí el `tx.clone()`.
- **Esperar orden garantizado.** `mpsc` conserva el orden **por emisor**, no el orden global entre emisores distintos.
- **`send` puede fallar.** Si el receptor se destruye antes, `send` devuelve `Err`. Aquí el `expect` documenta que eso no debería pasar.
- **El canal es acotado solo si usas `sync_channel`.** `mpsc::channel()` es asíncrono y sin límite práctico; si necesitas contrapresión, existe `mpsc::sync_channel(n)`.
- **Un solo receptor.** Si necesitas varios consumidores, `mpsc` no basta: tendrías que envolver el receptor en `Arc<Mutex<_>>` o usar otra librería.
