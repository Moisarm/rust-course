# Sección 10.5 — Los traits `Send` y `Sync`

## ¿De qué trata este paquete?

Rust no se limita a ofrecer herramientas para concurrencia: también clasifica los tipos según si son seguros de usar entre hilos. Esa clasificación vive en dos traits, `Send` y `Sync`, que el compilador aplica automáticamente y que aparecen en los mensajes de error cuando intentas algo peligroso.

Este paquete muestra ambos traits en acción: una función genérica que exige `Send`, otra que exige `Sync`, y un `Arc<Mutex<Vec<i32>>>` compartido entre tres hilos para comprobar que la teoría se traduce en código que compila.

## Conceptos clave

**1. `Send`: se puede mover a otro hilo.** Un tipo es `Send` si transferir su propiedad a otro hilo es seguro. Casi todos los tipos lo son; las excepciones típicas son `Rc<T>` y los punteros crudos.

```rust
fn mover<T: Send>(valor: T) -> T { valor }
let n = mover(10); // i32 es Send
```

**2. `Sync`: se puede compartir por referencia.** Un tipo es `Sync` si `&T` puede usarse desde varios hilos a la vez. `Mutex<T>` es `Sync` si `T` es `Send`, porque el candado controla el acceso.

```rust
fn compartir<T: Sync>(_: &T) {}
compartir(&"texto"); // &str es Sync
```

**3. Son *auto traits*.** No los implementas a mano: el compilador los deduce según los campos del tipo. Si un struct contiene un `Rc`, deja de ser `Send` automáticamente.

**4. `thread::spawn` exige `Send + 'static`.** El cierre que pasas al hilo debe poder moverse y vivir lo suficiente. Los errores de `Send` suelen aparecer al intentar mover un `Rc` a un hilo.

**5. `Sync` y `Send` se combinan.** `Arc<T>` es `Send + Sync` solo si `T` lo es. `Arc<Mutex<T>>` funciona porque `Mutex` aporta la sincronización que falta.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `send_sync`, edición 2021, sin dependencias externas. Todo el código está en `src/main.rs`.

Primero aparecen las dos funciones genéricas que dan nombre a la sección:

```rust
fn requiere_send<T: Send>(valor: T) -> T {
    valor
}

fn requiere_sync<T: Sync>(_: &T) {
    println!("El tipo puede compartirse por referencia de forma segura.");
}
```

`requiere_send` no hace nada especial: recibe y devuelve el valor. Su utilidad es la **restricción** `T: Send`; si le pasas un tipo que no es `Send`, el compilador se queja. `requiere_sync` ni siquiera usa el valor, solo recibe una referencia y demuestra que `&T` es compartible.

`main` prueba ambas con tipos cotidianos:

```rust
let numero = requiere_send(10);
println!("Número enviado de forma segura: {numero}");

let texto = String::from("Rust verifica seguridad entre threads");
let texto = requiere_send(texto);
requiere_sync(&texto);
```

`10` se infiere como `i32`, que es `Send`. El `String` se mueve a `requiere_send` y se devuelve; la variable se reasigna con el resultado (shadowing). Luego se pasa `&texto` a `requiere_sync`: `String` es `Sync`, así que compila.

La segunda parte lleva los traits a la práctica con estado compartido:

```rust
let datos = Arc::new(Mutex::new(vec![1, 2, 3]));
let mut handles = Vec::new();

for incremento in [10, 20, 30] {
    let datos_compartidos = Arc::clone(&datos);

    let handle = thread::spawn(move || {
        let mut valores = datos_compartidos
            .lock()
            .expect("El mutex debería poder bloquearse.");

        valores.push(incremento);
    });

    handles.push(handle);
}
```

Cada hilo clona el `Arc`, bloquea el mutex y añade un número al vector. Que esto compile es la prueba implícita de que `Arc<Mutex<Vec<i32>>>` es `Send`: si no lo fuera, `thread::spawn` rechazaría el cierre.

Después se unen los hilos y se imprime el vector final:

```rust
for handle in handles {
    handle.join().expect("El thread no debería fallar.");
}

println!("Datos finales: {:?}", datos.lock().expect("Mutex disponible"));
```

El vector empieza con tres elementos y termina con seis: `1, 2, 3` más `10, 20, 30`. El orden de los tres añadidos depende de qué hilo consigue el candado primero, así que `[1, 2, 3, 10, 20, 30]` es solo una de las salidas posibles.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p send_sync
```

Salida esperada (el orden final de `10, 20, 30` puede variar):

```text
Número enviado de forma segura: 10
El tipo puede compartirse por referencia de forma segura.
Datos finales: [1, 2, 3, 10, 20, 30]
```

Siempre se ven las dos primeras líneas en ese orden y un vector de seis enteros. Lo único variable es la posición relativa de `10`, `20` y `30`.

Para comprobar la compilación:

```bash
cargo check -p send_sync
```

El paquete no incluye tests.

## Errores comunes y puntos a tener en cuenta

- **`Rc<T>` no es `Send`.** Si intentas moverlo a un hilo, el compilador lo rechaza. Usa `Arc` cuando necesites propiedad compartida entre hilos.
- **`RefCell<T>` no es `Sync`.** Su control de préstamos no es atómico. Para concurrencia usa `Mutex` o `RwLock`.
- **`Cell<T>` tampoco es `Sync`.** Misma razón: mutación interior sin sincronización.
- **`Send` no significa "seguro para siempre".** Significa que mover la propiedad es seguro. Puedes seguir teniendo carreras si compartes `&mut` sin sincronización, cosa que el *borrow checker* ya impide.
- **Los traits son automáticos, no mágicos.** Si un struct tuyo contiene un campo no `Send`, el struct completo deja de serlo. Revisa los mensajes del compilador: suelen señalar el campo problemático.
- **`'static` es otro requisito de `spawn`.** `Send` no lo sustituye; ambos aparecen en la firma de `thread::spawn`.
