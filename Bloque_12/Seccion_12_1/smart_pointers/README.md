# Sección 12.1 — Smart pointers: `Box`, `Rc` y `Arc`

## ¿De qué trata este paquete?

Un **smart pointer** es un tipo que se comporta como un puntero pero añade información y comportamiento extra: sabe cuándo liberar la memoria, cuántos dueños tiene el dato o si puede compartirse entre hilos. En Rust, los más habituales son `Box<T>`, `Rc<T>` y `Arc<T>`.

Este paquete los usa en tres situaciones concretas: una lista enlazada recursiva con `Box`, una configuración compartida por varios módulos con `Rc` y un mensaje leído por tres hilos con `Arc`. No hay dependencias externas: todo viene de la biblioteca estándar.

## Conceptos clave

**1. Un solo dueño con `Box<T>`.** `Box` guarda el valor en el heap y deja en el stack un puntero. Al salir de ámbito, el valor se libera automáticamente. Es útil para tipos recursivos, porque rompe el tamaño infinito:

```rust
enum Lista {
    Nodo(i32, Box<Lista>),
    Fin,
}
```

**2. Conteo de referencias con `Rc<T>`.** `Rc` permite varios dueños dentro de un mismo hilo. Cada `Rc::clone` incrementa un contador; cuando llega a cero, el dato se libera. No es atómico, así que no se puede enviar a otro hilo.

```rust
let a = Rc::new(String::from("compartido"));
let b = Rc::clone(&a);
```

**3. Conteo atómico con `Arc<T>`.** `Arc` es la versión de `Rc` segura entre hilos (*Atomically Reference Counted*). Su contador usa operaciones atómicas, por eso puede moverse a varios `thread::spawn`.

```rust
let dato = Arc::new(42);
let copia = Arc::clone(&dato);
```

**4. `Deref` hace que se usen como referencias.** Puedes llamar métodos del valor interno directamente (`configuracion.nombre_app`) porque los smart pointers implementan `Deref`.

**5. `Rc::strong_count` muestra los dueños vivos.** Sirve para observar el conteo; no es una herramienta para "liberar" manualmente.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` solo declara el paquete `smart_pointers`, edición 2021 y ninguna dependencia. `main.rs` importa `Rc`, `Arc` y `thread`.

Primero define la lista recursiva y una función que la recorre:

```rust
enum Lista {
    Nodo(i32, Box<Lista>),
    Fin,
}

fn longitud_lista(lista: &Lista) -> usize {
    match lista {
        Lista::Nodo(_, siguiente) => 1 + longitud_lista(siguiente),
        Lista::Fin => 0,
    }
}
```

El campo `Box<Lista>` es obligatorio: sin él, `Lista` contendría otra `Lista` del mismo tamaño y el compilador no podría calcular cuánta memoria reservar. En `main` se construye `10 -> 20 -> 30 -> Fin` y se imprime el `Debug` y la longitud:

```rust
let lista = Lista::Nodo(
    10,
    Box::new(Lista::Nodo(20, Box::new(Lista::Nodo(30, Box::new(Lista::Fin))))),
);
println!("Lista enlazada: {lista:?}");
println!("Longitud de la lista: {}", longitud_lista(&lista));
```

Después se crea una `Configuracion` dentro de un `Rc` y se clona dos veces para simular dos módulos que la comparten:

```rust
let configuracion = Rc::new(Configuracion { /* ... */ });
let modulo_reportes = Rc::clone(&configuracion);
let modulo_usuarios = Rc::clone(&configuracion);
println!("Referencias Rc activas: {}", Rc::strong_count(&configuracion));
```

`Rc::clone` no copia la `String`; solo aumenta el contador. Por eso el conteo impreso es `3`: el dueño original más los dos clones. Ambos módulos leen campos distintos (`nombre_app` y `modo`) sin conflicto.

Por último, `Arc` se comparte con tres hilos. Cada iteración clona el `Arc`, y el `move` transfiere esa copia al cierre del hilo:

```rust
let mensaje_compartido = Arc::new(String::from("Procesamiento concurrente con Arc"));

for id in 1..=3 {
    let mensaje = Arc::clone(&mensaje_compartido);
    let handle = thread::spawn(move || {
        println!("Thread {id} recibió: {mensaje}");
    });
    handles.push(handle);
}
```

Luego se recogen todos los `JoinHandle` con `join()`. El orden de los mensajes de los hilos puede variar, pero los tres reciben el mismo texto porque `Arc<String>` es de solo lectura compartida.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p smart_pointers
```

Salida esperada (el orden de las tres líneas de hilos puede cambiar):

```text
Lista enlazada: Nodo(10, Nodo(20, Nodo(30, Fin)))
Longitud de la lista: 3
Reportes usa: CursoRust
Usuarios usa modo: aprendizaje
Referencias Rc activas: 3
Thread 1 recibió: Procesamiento concurrente con Arc
Thread 2 recibió: Procesamiento concurrente con Arc
Thread 3 recibió: Procesamiento concurrente con Arc
```

Puedes comprobar que compila sin ejecutar con:

```bash
cargo check -p smart_pointers
```
Es normal ver un aviso `field 0 is never read` sobre `Nodo(i32, Box<Lista>)`: el valor numérico se imprime con `Debug` pero la función solo usa el campo `siguiente`.

## Errores comunes y puntos a tener en cuenta

- **Intentar mover un `Rc` a otro hilo.** `Rc` no implementa `Send`; el compilador lo rechaza. Usa `Arc` cuando haya hilos.
- **Querer modificar el dato compartido sin sincronización.** Ni `Rc` ni `Arc` permiten mutar el interior por sí solos; necesitas `RefCell` (un hilo) o `Mutex`/`RwLock` (varios).
- **Crear ciclos con `Rc`.** Dos `Rc` que se apuntan mutuamente nunca llegan a cero y filtran memoria; la solución habitual es `Weak`.
- **Olvidar que `strong_count` incluye al dueño original.** Si ves `3`, hay tres propietarios, no "dos clones".
- **Usar `Box` para compartir.** `Box` no clona el valor al copiar el puntero; sigue habiendo un único dueño. Para compartir, `Rc` o `Arc`.
