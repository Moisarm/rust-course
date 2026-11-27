# Sección 8.1 — Organización del código con módulos

## ¿De qué trata este paquete?

Cuando un programa empieza a crecer, meter todo en `main.rs` se vuelve un caos. Los **módulos** de Rust son la forma de repartir el código en archivos y grupos con nombre, como si fueran cajones etiquetados: uno para usuarios, otro para reportes, etc.

Este paquete muestra el caso más pequeño posible: un `main.rs` que declara dos módulos (`usuarios` y `reportes`), usa lo que exponen y deja claro qué debe ser `pub` para poder cruzar la frontera entre archivos.

## Conceptos clave

**Módulo (`mod`)**: una unidad de organización. Se declara con `mod` y vive en un archivo con el mismo nombre.

```rust
mod usuarios;      // busca src/usuarios.rs
mod reportes;      // busca src/reportes.rs
```

**Visibilidad (`pub`)**: por defecto todo es privado, incluso entre módulos del mismo paquete. Si `main.rs` quiere usar `Usuario`, el struct debe ser público.

```rust
pub struct Usuario { /* ... */ }
pub fn generar_resumen(...) { /* ... */ }
```

**Rutas (`crate::`)**: desde dentro de un módulo, `crate` se refiere a la raíz del paquete actual.

**`use`**: trae nombres al ámbito actual para no escribir la ruta completa cada vez.

```rust
use reportes::generar_resumen;
use usuarios::Usuario;
```

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: solo declara el paquete `modulos` con edición 2021.

```toml
[package]
name = "modulos"
version = "0.1.0"
edition = "2021"
```

### `src/usuarios.rs`

Define la entidad del dominio. Observa que el struct es `pub`, pero sus campos **no**:

```rust
pub struct Usuario {
    nombre: String,
    email: String,
}
```

El constructor y los accesos también son públicos:

```rust
pub fn nuevo(nombre: &str, email: &str) -> Self { ... }
pub fn nombre(&self) -> &str { &self.nombre }
```

`email_oculto` demuestra por qué conviene encapsular: guarda el correo completo, pero solo devuelve una versión enmascarada.

```rust
let dominio = self.email.split('@').nth(1).unwrap_or("desconocido");
format!("***@{dominio}")
```

Si el dominio no existe, `unwrap_or` evita un pánico.

### `src/reportes.rs`

Importa el tipo desde otro módulo del mismo paquete y genera un texto:

```rust
use crate::usuarios::Usuario;

pub fn generar_resumen(usuario: &Usuario) -> String {
    format!(
        "Resumen: {} tiene correo {}",
        usuario.nombre(),
        usuario.email_oculto()
    )
}
```

Recibe `&Usuario` (préstamo, no lo consume) y usa los métodos públicos.

### `src/main.rs`

Declara los módulos, importa los elementos y arma el flujo:

```rust
mod usuarios;
mod reportes;

use reportes::generar_resumen;
use usuarios::Usuario;

fn main() {
    let usuario = Usuario::nuevo("Ana", "ana@example.com");

    println!("Usuario registrado: {}", usuario.nombre());
    println!("{}", generar_resumen(&usuario));
}
```

## Cómo ejecutarlo paso a paso

Siempre desde la raíz del workspace `CursoRust`:

```bash
cargo run -p modulos
```

Salida esperada:

```text
Usuario registrado: Ana
Resumen: Ana tiene correo ***@example.com
```

## Errores comunes y puntos a tener en cuenta

- **Olvidar `pub`**: si `Usuario` o `generar_resumen` no fueran públicos, `main.rs` daría error de visibilidad. La regla es: público lo que cruza de módulo.
- **Confundir archivo con módulo**: `mod usuarios;` solo funciona si existe `src/usuarios.rs` (o `src/usuarios/mod.rs`). El nombre debe coincidir.
- **Intentar leer campos privados**: desde `main.rs`, `usuario.email` no compila; hay que usar los métodos.
- **`use crate::...` vs `use ...`**: una ruta sin `crate::` se busca en el ámbito local; usar `crate::` evita ambigüedades.
- **No hay `lib.rs`**: aquí todo cuelga del binario, por eso los módulos se declaran en `main.rs`.
