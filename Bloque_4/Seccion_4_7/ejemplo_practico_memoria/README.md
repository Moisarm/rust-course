# Sección 4.7 — Ejemplo práctico de memoria

## ¿De qué trata este paquete?

Esta sección integra todo lo aprendido en el bloque: referencias, slices, borrowing mutable, `Option`, lifetimes y colecciones. La idea es diseñar funciones que **lean sin copiar**, **modifiquen solo lo necesario** y **devuelvan préstamos** en lugar de duplicar datos.

El programa modela un pequeño catálogo de productos con `Vec<Producto>`. Sobre él se imprimen datos, se calcula un total, se añade una etiqueta a un producto y se busca uno por nombre. Ninguna de esas operaciones necesita quedarse con el catálogo completo.

## Conceptos clave

- **Struct con datos propios**: `Producto` es dueño de su `String` y de su `Vec<String>`; moverlo mueve todo eso.
  ```rust
  struct Producto { nombre: String, precio: f64, etiquetas: Vec<String> }
  ```
- **Parámetros como slice (`&[T]`)**: aceptan arrays, vectores o partes de ellos sin tomar ownership ni exigir un tipo concreto.
- **Préstamo mutable puntual (`&mut T`)**: permite modificar un elemento sin mover la colección.
- **Retornar referencias con lifetime**: `Option<&'a Producto>` devuelve una vista al producto encontrado, no una copia.
- **`Option` para búsquedas**: expresa de forma explícita que el producto puede no existir, sin usar valores centinela.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` define el binario `ejemplo_practico_memoria` (edición 2021) y el código está en `src/main.rs`.

El modelo de datos tiene tres campos:

```rust
struct Producto {
    nombre: String,
    precio: f64,
    etiquetas: Vec<String>,
}
```

Las dos primeras funciones reciben un slice de productos, es decir, solo miran:

```rust
fn imprimir_catalogo(productos: &[Producto]) {
    println!("Catálogo:");
    for producto in productos {
        println!("- {}: ${:.2}", producto.nombre, producto.precio);
    }
}
```

`imprimir_catalogo` recorre con `for producto in productos` y usa `{:.2}` para mostrar el precio con dos decimales. `calcular_total` sigue el mismo patrón, acumulando `producto.precio` en un `f64`.

La búsqueda es el ejemplo de retorno prestado:

```rust
fn buscar_producto<'a>(productos: &'a [Producto], nombre: &str) -> Option<&'a Producto> {
    for producto in productos {
        if producto.nombre == nombre {
            return Some(producto);
        }
    }
    None
}
```

El lifetime `'a` ata el resultado al slice `productos`, no al `nombre`: el producto devuelto vive mientras viva el catálogo. La comparación `producto.nombre == nombre` funciona porque `String` puede compararse con `&str`.

La modificación se hace con un préstamo mutable de un solo elemento:

```rust
fn agregar_etiqueta(producto: &mut Producto, etiqueta: &str) {
    producto.etiquetas.push(String::from(etiqueta));
}
```

Aquí sí se crea un `String` nuevo, porque `etiquetas` necesita ser dueña de sus valores. El resto del `Producto` no se copia.

En `main` se construye el vector con `vec![...]`, se imprime el catálogo, se calcula el total (`850.00 + 4200.00 = 5050.00`), se añade `"oferta"` al primer producto con `&mut productos[0]` y se busca `"Teclado"`. El `match` sobre el `Option` imprime el nombre y las etiquetas, que ya incluyen la nueva.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la **raíz del workspace** (`CursoRust/`).
2. Ejecuta el paquete con el nombre real de `Cargo.toml`:

   ```bash
   cargo run -p ejemplo_practico_memoria
   ```

3. Salida esperada:

   ```text
   Catálogo:
   - Teclado: $850.00
   - Monitor: $4200.00
   Total del catálogo: $5050.00
   Producto encontrado: Teclado
   Etiquetas: ["periférico", "oferta"]
   ```

4. Para comprobar la compilación: `cargo check -p ejemplo_practico_memoria`.

## Errores comunes y puntos a tener en cuenta

- **Clonar el vector para leerlo**: `imprimir_catalogo(&productos)` basta; `.clone()` duplicaría todos los `String` y sus etiquetas.
- **Pedir `Vec<Producto>` por valor**: la función se quedaría con el catálogo y `main` no podría seguir usándolo.
- **Mezclar préstamos**: no puedes mantener un `&Producto` de `buscar_producto` y a la vez pedir `&mut` sobre el mismo vector.
- **Indexar sin comprobar**: `productos[0]` entra en pánico si el vector está vacío; en código real conviene usar `get(0)` o `first_mut()`.
- **Comparar mal los tipos**: `producto.nombre == nombre` es válido, pero comparar `String` con `String` moviendo el valor no lo sería.
- **Devolver una copia en la búsqueda**: devolver `Producto` exigiría clonar; `Option<&Producto>` es más barato y expresa mejor la intención.
