# Sección 8.7 — Proyecto reestructurado por responsabilidades

## ¿De qué trata este paquete?

Este es el cierre del bloque: tomar un proyecto y repartirlo en módulos con responsabilidades claras. En lugar de un `main.rs` gigante, hay una librería (`lib.rs`) que declara tres módulos: **modelos** (qué es un producto), **servicios** (qué operaciones se hacen) y **reportes** (cómo se muestra).

## Conceptos clave

**Módulo público**: se declara con `pub mod` en `lib.rs` para que el binario pueda usarlo.

```rust
pub mod modelos;
pub mod servicios;
pub mod reportes;
```

**Modelo de dominio**: un struct que representa una entidad del problema, como `Producto`.

**Servicio**: función que opera sobre los modelos (filtrar, sumar, etc.).

**Reporte / presentación**: código que convierte datos en texto legible.

**Separación de responsabilidades**: cada módulo cambia por un motivo distinto.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Manifiesto sin dependencias externas. El package genera librería y binario.

### `src/lib.rs` — el índice de la librería

```rust
pub mod modelos;
pub mod servicios;
pub mod reportes;
```

### `src/modelos.rs` — las entidades

`Producto` deriva `Debug` (para imprimir con `{:?}`) y `Clone` (para duplicar). Todos sus campos son públicos para que servicios y reportes los lean:

```rust
#[derive(Debug, Clone)]
pub struct Producto {
    pub nombre: String,
    pub precio: f64,
    pub disponible: bool,
}
```

El constructor evita repetir la creación de campos.

### `src/servicios.rs` — la lógica

`filtrar_disponibles` recorre la lista y devuelve **referencias** a los productos que cumplen la condición:

```rust
pub fn filtrar_disponibles(productos: &[Producto]) -> Vec<&Producto> {
    productos
        .iter()
        .filter(|producto| producto.disponible)
        .collect()
}
```

Devolver `&Producto` evita copiar los datos.

`calcular_total` suma los precios de esas referencias:

```rust
pub fn calcular_total(productos: &[&Producto]) -> f64 {
    productos.iter().map(|producto| producto.precio).sum()
}
```

El tipo `&[&Producto]` es justo lo que produce el filtro.

### `src/reportes.rs` — la salida
Recibe un título y el slice de referencias, e imprime una línea por producto con dos decimales:

```rust
pub fn imprimir_productos(titulo: &str, productos: &[&Producto]) {
    println!("{titulo}");

    for producto in productos {
        println!("- {}: ${:.2}", producto.nombre, producto.precio);
    }
}
```

### `src/main.rs` — la coordinación

Crea los productos, filtra, calcula e imprime:

```rust
let disponibles = filtrar_disponibles(&productos);
let total = calcular_total(&disponibles);

imprimir_productos("Productos disponibles:", &disponibles);
println!("Total disponible: ${total:.2}");
```

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`:

```bash
cargo run -p proyecto_reestructurado
```

Salida esperada:

```text
Productos disponibles:
- Teclado: $850.00
- Monitor: $4200.00
Total disponible: $5050.00
```

No hay pruebas automatizadas en este paquete; `cargo test -p proyecto_reestructurado` compila y ejecuta 0 tests.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `pub mod`**: si un módulo no es público en `lib.rs`, `main.rs` no puede importarlo.
- **Mezclar capas**: imprimir dentro de `servicios.rs` o calcular dentro de `reportes.rs` rompe la separación. Mantén cada responsabilidad en su archivo.
- **Problemas de préstamos**: `disponibles` contiene referencias a `productos`; no muevas ni modifiques `productos` mientras lo uses.
- **Confundir `&[Producto]` con `&[&Producto]`**: el filtro produce referencias, por eso el total y el reporte reciben `&[&Producto]`. Ajustar el tipo evita errores del compilador.
- **Añadir un campo a `Producto`**: actualiza el constructor `nuevo`; si no, la compilación fallará.
