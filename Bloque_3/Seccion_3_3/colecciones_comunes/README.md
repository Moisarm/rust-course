# Sección 3.3 — Colecciones comunes

## ¿De qué trata este paquete?

Los arrays sirven cuando el tamaño es fijo, pero en un programa real las listas
crecen. Ahí entra `Vec<T>`, una lista dinámica. Y cuando necesitas buscar un valor
por su nombre en lugar de por su posición, entra `HashMap<K, V>`, que asocia
claves con valores.

Este paquete usa ambas colecciones con ejemplos cotidianos.

## Conceptos clave

**1. `Vec<T>`: lista dinámica del mismo tipo.** Puede crecer y encogerse, mantiene
el orden y guarda sus elementos en el heap.

```rust
let mut tareas: Vec<String> = Vec::new();
tareas.push(String::from("Leer"));
```

**2. `HashMap<K, V>`: diccionario clave → valor.** Cada clave es única y el
acceso es rápido. La clave debe poder compararse y aplicarse un hash (por eso
`String` es habitual).

```rust
use std::collections::HashMap;
let mut notas: HashMap<String, u32> = HashMap::new();
notas.insert(String::from("Ana"), 95);
```

**3. Buscar devuelve `Option`, no un *panic*.** `get` puede no encontrar nada; el
`match` te obliga a contemplar ambos casos.

```rust
match notas.get("Ana") {
    Some(nota) => println!("{nota}"),
    None => println!("No encontrado"),
}
```

**4. Recorrer por referencia.** `for tarea in &tareas` presta cada elemento en
lugar de moverlo; así el vector sigue disponible después.

```rust
for tarea in &tareas { println!("{tarea}"); }
```

## ¿Cómo funciona el código de este paquete?

El único archivo de código es `src/main.rs`. `Cargo.toml` no necesita
dependencias; solo declara el paquete:

```toml
[package]
name = "colecciones_comunes"
version = "0.1.0"
edition = "2021"
```

El `main` empieza contrastando un array fijo de tres calificaciones con un
`Vec<String>` que se llena con `push`. El `mut` es obligatorio porque el vector
cambia de tamaño:

```rust
let calificaciones_fijas = [90, 85, 100];
let mut tareas: Vec<String> = Vec::new();
tareas.push(String::from("Leer documentación"));
tareas.push(String::from("Practicar con Cargo"));
tareas.push(String::from("Resolver ejercicios"));
```

Se recorre con `for tarea in &tareas` y se lee la primera posición con `&tareas[0]`;
como sabemos que hay al menos un elemento, el índice directo es seguro aquí.

Después se crea el `HashMap<String, u32>` de puntajes y se insertan tres pares.
La búsqueda usa una clave prestada con `&nombre`:

```rust
let nombre = String::from("Ana");
match puntajes.get(&nombre) {
    Some(puntaje) => println!("Puntaje de {nombre}: {puntaje}"),
    None => println!("No se encontró puntaje para {nombre}"),
}
```

La segunda mitad repite el patrón con un `Vec<String>` de compras y un
`HashMap<String, u32>` de inventario. El valor numérico se imprime como «precio»
en el mensaje, aunque la variable es una cantidad.

## Cómo ejecutarlo paso a paso

1. Ve a la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p colecciones_comunes
```

3. Salida esperada (el bloque del `HashMap` puede aparecer en otro orden):

```text
Array fijo: [90, 85, 100]
Lista de tareas:
- Leer documentación
- Practicar con Cargo
- Resolver ejercicios
Primera tarea: Leer documentación
Puntaje de Ana: 95
Sofía: 100
Luis: 87
Ana: 95
Producto: manzanas
Producto: peras
Producto: mandarinas
Producto: cerezas
Se encontró peras, precio: 3
```

## Errores comunes y puntos a tener en cuenta

- **`v[10]` puede hacer *panic***: usa `v.get(10)` si el índice no es seguro y
  maneja el `Option`.
- **El orden de un `HashMap` no es el de inserción**: no dependas de él en la
  salida. Para orden garantizado, ordena las claves antes de recorrer.
- **No puedes modificar una colección mientras la recorres por referencia**: el
  préstamo inmutable del `for` impide llamar a `push` dentro del bucle.
- **`Vec::new()` necesita saber el tipo**: si lo dejas vacío, anota
  `Vec<String>` o inicialízalo con `vec![]`.
