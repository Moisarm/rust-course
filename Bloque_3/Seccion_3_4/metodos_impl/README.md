# Sección 3.4 — Métodos e `impl`

## ¿De qué trata este paquete?

Un `struct` solo agrupa datos; la conducta se añade aparte, en un bloque `impl`.
Ahí viven las **funciones asociadas** (se llaman sobre el tipo, como
`Cuenta::nueva(...)`) y los **métodos** (se llaman sobre una instancia, como
`cuenta.depositar(500.0)`).

Este paquete modela una cuenta bancaria y un curso. Con ellos se ven las cuatro
formas de recibir la instancia: `self`, `&self`, `&mut self` y ninguna. La
diferencia no es cosmética: decide si el método lee, modifica o consume el valor.

## Conceptos clave

**1. `&self`: leer sin tomar posesión.** El método consulta los campos y la
instancia sigue usable después.

```rust
fn resumen(&self) -> String {
    format!("{} tiene saldo", self.titular)
}
```

**2. `&mut self`: modificar.** Requiere que la variable sea `mut` y presta la
instancia de forma exclusiva mientras dura la llamada.

```rust
fn depositar(&mut self, cantidad: f64) {
    self.saldo += cantidad;
}
```

**3. `self`: consumir.** El método se lleva la instancia; después de llamarlo ya
no puedes usar la variable original.

```rust
fn cerrar(self) -> String { /* ... */ }
```

**4. Función asociada y `Self`.** No lleva `self`; se invoca con `Tipo::nombre`.
`Self` es un alias del tipo donde está el `impl`, útil al construir.

```rust
impl Cuenta {
    fn nueva(titular: &str, saldo: f64) -> Self { /* ... */ }
}
```

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` declara el paquete sin dependencias:

```toml
[package]
name = "metodos_impl"
version = "0.1.0"
edition = "2021"
```

En `src/main.rs` se definen dos structs: `Cuenta` (titular y saldo `f64`) y
`Curso` (nombre, inscritos y cupo). El primer `impl` muestra los cuatro estilos.
La función asociada convierte el `&str` recibido en un `String` propio, porque el
struct debe ser dueño de sus datos:

```rust
impl Cuenta {
    fn nueva(titular: &str, saldo_inicial: f64) -> Self {
        Self {
            titular: String::from(titular),
            saldo: saldo_inicial,
        }
    }
```

`resumen` solo lee (`&self`), `depositar` modifica (`&mut self`) y `cerrar` recibe
`self`, así que se queda con la cuenta y devuelve el mensaje final:

```rust
fn cerrar(self) -> String {
    format!("Cuenta de {} cerrada con ${:.2}", self.titular, self.saldo)
}
```

El `impl Curso` sigue el mismo patrón con otros nombres (`new`, no `nueva`).
Lo interesante está en `inscribir_estudiante`: recibe `&mut self`, comprueba
`self.hay_cupo()` (que usa `&self`) y solo entonces incrementa el contador. Rust
permite ese préstamo interno porque la lectura termina antes de la escritura; si
no hay cupo, imprime «No hay cupos disponibles».

En `main`, `cuenta` se declara `mut` porque se va a depositar. Se imprime el
resumen, se suman 500.0, se vuelve a imprimir y finalmente `cerrar()` consume la
cuenta y devuelve el mensaje de cierre. Al final se crea un curso con 50 de 100
inscritos y se inscribe uno más, que pasa a 51.

## Cómo ejecutarlo paso a paso

1. Abre la terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p metodos_impl
```

3. Salida esperada:

```text
Ana tiene un saldo de $1500.00
Ana tiene un saldo de $2000.00
Cuenta de Ana cerrada con $2000.00
Se inscribió un estudiante en Rust Course, total: 51
```

Para revisar solo la compilación: `cargo check -p metodos_impl`.

## Errores comunes y puntos a tener en cuenta

- **Usar la instancia después de un método que toma `self`**: tras
  `cuenta.cerrar()`, cualquier uso de `cuenta` da error de *borrow of moved
  value*. Ordena esas llamadas al final.
- **Olvidar `mut`**: llamar a un método `&mut self` sobre una variable no mutable
  no compila; declara `let mut cuenta = ...`.
- **Elegir mal el receptor**: si el método no cambia nada, usa `&self`; con
  `&mut self` bloqueas otros préstamos innecesariamente.
- **Confundir función asociada con método**: `Cuenta::nueva(...)` se llama sobre
  el tipo; `Cuenta.nueva(...)` no existe como sintaxis.
- **No devolver `Self` al construir**: si la función asociada no retorna la
  instancia, el `main` no puede guardar el valor.
