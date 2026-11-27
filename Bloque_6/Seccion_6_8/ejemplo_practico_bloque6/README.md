# Sección 6.8 — Ejemplo práctico: gestor de tareas de estudio

## ¿De qué trata este paquete?

Este paquete integra todo lo del Bloque 6 en un programa pequeño pero real:
una lista de tareas de estudio con prioridad y estado. No hay ideas nuevas; la
gracia es ver cómo genéricos, traits, closures, iteradores y lifetimes
colaboran en el mismo archivo.

## Conceptos clave

**1. Modelar con `struct`.** `Tarea` agrupa `titulo`, `completada` y `prioridad`.

**2. Trait común.** `Describible` declara `fn describir(&self) -> String`.

**3. Genérico con bound.** `imprimir_reporte<T>` acepta cualquier tipo que
cumpla `T: Describible`, no solo `Tarea`: es reutilizable y tipado.

**4. Closure como criterio.** `filtrar_tareas` recibe una `Fn(&Tarea) -> bool`;
el criterio se decide en la llamada, no dentro de la función.

**5. Lifetime en el retorno.** `tarea_mayor_prioridad` devuelve una referencia
al slice de entrada; `'a` garantiza que no viva más que ese slice.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `ejemplo_practico_bloque6`, edición 2021,
sin dependencias. Todo está en `src/main.rs`.

`Tarea` deriva `Debug`, `Clone` y `PartialEq`. La implementación de
`Describible` convierte el booleano en texto y lo combina con `format!`:

```rust
impl Describible for Tarea {
    fn describir(&self) -> String {
        let estado = if self.completada { "completada" } else { "pendiente" };

        format!("{} - prioridad {} - {}", self.titulo, self.prioridad, estado)
    }
}
```

`imprimir_reporte` recorre un slice de cualquier `T: Describible` con un `for`
y llama a `describir()`. `filtrar_tareas` aplica la closure al iterador y
devuelve un `Vec<&Tarea>`: no copia tareas, devuelve referencias.

```rust
fn filtrar_tareas<F>(tareas: &[Tarea], criterio: F) -> Vec<&Tarea>
where
    F: Fn(&Tarea) -> bool,
{
    tareas.iter().filter(|tarea| criterio(tarea)).collect()
}
```

La búsqueda del máximo usa un lifetime explícito. `max_by_key` compara por
`prioridad` y devuelve `Option<&Tarea>`; si el slice estuviera vacío, `None`:

```rust
fn tarea_mayor_prioridad<'a>(tareas: &'a [Tarea]) -> Option<&'a Tarea> {
    tareas.iter().max_by_key(|tarea| tarea.prioridad)
}
```

En `main` se crean tres tareas y se llama a `imprimir_reporte(&tareas)`. Al
filtrar pendientes, se recorre con `&tarea` para no mover la referencia:

```rust
let pendientes = filtrar_tareas(&tareas, |tarea| !tarea.completada);

println!("Tareas pendientes:");
for tarea in &pendientes {
    println!("{}", tarea.describir());
}
```

Se extraen los títulos con prioridad `>= 4` con `filter`, `map` y `collect`.
El `.clone()` es necesario porque `titulo` es `String` y el vector sigue en uso:

```rust
let titulos_importantes: Vec<String> = tareas
    .iter()
    .filter(|tarea| tarea.prioridad >= 4)
    .map(|tarea| tarea.titulo.clone())
    .collect();
```

El cierre usa `match` sobre el `Option`: `Some` imprime `describir()` y
`None` muestra "No hay tareas registradas.".

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p ejemplo_practico_bloque6
```

Salida esperada:

```text
Reporte completo:
Leer capítulo de generics - prioridad 2 - completada
Practicar traits - prioridad 5 - pendiente
Resolver ejercicio de iterators - prioridad 4 - pendiente
Tareas pendientes:
Practicar traits - prioridad 5 - pendiente
Resolver ejercicio de iterators - prioridad 4 - pendiente
Títulos importantes: ["Practicar traits", "Resolver ejercicio de iterators"]
Mayor prioridad: Practicar traits - prioridad 5 - pendiente
```

3. Verifica la compilación sin ejecutar:
   `cargo check -p ejemplo_practico_bloque6`.

## Errores comunes y puntos a tener en cuenta

- **Olvidar que `filtrar_tareas` devuelve referencias.** El `Vec<&Tarea>` no
  puede vivir más que `tareas`; si lo devuelves, necesitarás lifetimes.
- **Mover `String` en `map`.** Sin `.clone()` el título se movería fuera de la
  tarea. Clona o devuelve `&str`.
- **Confundir `max_by_key` con `max`.** `Tarea` no implementa `Ord`, así que
  hay que indicar la clave (`prioridad`) que se compara.
- **El `for tarea in &pendientes`.** Recorrer por referencia evita mover el
  vector de referencias y permite seguir usándolo.
- **Cambiar el bound de `imprimir_reporte`.** Si quitas `T: Describible`, el
  método `describir()` deja de existir para `T`.
- **Prioridades fuera de rango.** `u8` acepta `0..=255`; si el dominio real es
  `1..=5`, valídalo al construir la tarea.
