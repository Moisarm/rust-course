# Sección 12.5 — Rust según el dominio de aplicación

## ¿De qué trata este paquete?

Rust se usa en terrenos muy distintos: servidores web, herramientas de terminal, microcontroladores y módulos para el navegador. El lenguaje es el mismo, pero las prioridades cambian: en backend importan la concurrencia y la observabilidad; en embedded, la memoria y el acceso al hardware; en WebAssembly, el tamaño del binario y la frontera con JavaScript.

Este paquete compara esos cuatro dominios con un `enum`, un `struct` de recomendaciones y `match`. No ejecuta servicios, ni hardware real: solo imprime un resumen de enfoque, herramientas habituales y el cuidado principal de cada dominio.

## Conceptos clave

**1. Un `enum` modela alternativas cerradas.** Cada variante representa un caso posible. El compilador obliga a cubrirlas todas en un `match`, lo que evita olvidos al añadir dominios:

```rust
enum Dominio { Backend, Cli, Embedded, WebAssembly }
```

**2. `match` como tabla de decisión.** En lugar de una cadena de `if`, cada variante devuelve directamente su configuración. Es legible y exhaustivo.

**3. Datos estáticos prestados (`&'static str`).** Los textos y las listas de herramientas viven en el binario durante toda la ejecución; no hace falta asignar `String` ni clonar nada:

```rust
struct Recomendacion {
    enfoque: &'static str,
    herramientas: &'static [&'static str],
}
```

**4. Separar datos de presentación.** `recomendar` decide *qué* mostrar y `imprimir_recomendacion` decide *cómo* mostrarlo. Esa división facilita cambiar el formato sin tocar la lógica.

**5. El dominio cambia las prioridades, no la sintaxis.** El código Rust es igual en los cuatro casos; lo que cambia es el ecosistema, las restricciones y los riesgos que conviene vigilar.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `rust_por_dominio`, edición 2021, sin dependencias. Las herramientas que aparecen en el programa son solo texto informativo: `axum`, `tokio`, `clap`, `wasm-bindgen`, etc. **no están instaladas ni se importan**. Todo el código está en `src/main.rs`.

El enum `Dominio` tiene cuatro variantes (`Backend`, `Cli`, `Embedded`, `WebAssembly`). El struct `Recomendacion` agrupa tres textos: `enfoque`, `herramientas` y `cuidado_principal`.

La función `recomendar` hace `match` sobre el dominio y devuelve un `Recomendacion` distinto para cada uno. Por ejemplo, backend prioriza servicios y concurrencia:

```rust
Dominio::Backend => Recomendacion {
    enfoque: "servicios confiables y procesamiento concurrente",
    herramientas: &["axum", "tokio", "serde", "sqlx"],
    cuidado_principal: "manejo de errores, observabilidad y límites de concurrencia",
},
```

Y WebAssembly se centra en la integración con la web:

```rust
Dominio::WebAssembly => Recomendacion {
    enfoque: "módulos compilados para ejecutarse desde entornos web",
    herramientas: &["wasm-bindgen", "wasm-pack", "web-sys", "js-sys"],
    cuidado_principal: "tamaño del binario y frontera entre Rust y JavaScript",
},
```

`imprimir_recomendacion` recibe el dominio, obtiene la recomendación y la presenta en tres líneas. `herramientas.join(", ")` convierte el slice de textos en una sola cadena separada por comas:

```rust
fn imprimir_recomendacion(dominio: Dominio) {
    let recomendacion = recomendar(dominio);

    println!("Enfoque: {}", recomendacion.enfoque);
    println!("Herramientas comunes: {}", recomendacion.herramientas.join(", "));
    println!("Cuidado principal: {}", recomendacion.cuidado_principal);
}
```

Finalmente, `main` recorre los cuatro dominios en un orden fijo, separándolos con `---`:

```rust
imprimir_recomendacion(Dominio::Backend);
println!("---");
imprimir_recomendacion(Dominio::Cli);
println!("---");
imprimir_recomendacion(Dominio::Embedded);
println!("---");
imprimir_recomendacion(Dominio::WebAssembly);
```

El programa no lee argumentos ni pide datos: imprime siempre el mismo resumen.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p rust_por_dominio
```

Salida esperada (resumida, con los cuatro bloques separados por `---`):

```text
Enfoque: servicios confiables y procesamiento concurrente
Herramientas comunes: axum, tokio, serde, sqlx
Cuidado principal: manejo de errores, observabilidad y límites de concurrencia
---
Enfoque: herramientas rápidas y agradables de usar en terminal
Herramientas comunes: clap, std::fs, std::env, anyhow
Cuidado principal: mensajes de ayuda claros y errores accionables
---
Enfoque: programas cercanos al hardware y con recursos limitados
Herramientas comunes: embedded-hal, probe-rs, defmt, no_std
Cuidado principal: memoria limitada, consumo de energía y acceso a periféricos
---
Enfoque: módulos compilados para ejecutarse desde entornos web
Herramientas comunes: wasm-bindgen, wasm-pack, web-sys, js-sys
Cuidado principal: tamaño del binario y frontera entre Rust y JavaScript
```

Para comprobar la compilación:

```bash
cargo check -p rust_por_dominio
```

El ejercicio propuesto en el código pide añadir `CienciaDeDatos`; al hacerlo, el `match` dejará de ser exhaustivo hasta que agregues su recomendación.

## Errores comunes y puntos a tener en cuenta

- **Olvidar una variante en el `match`.** El compilador lo detecta, pero el mensaje puede ser largo; revisa todas las ramas al ampliar el enum.
- **Creer que las herramientas listadas son dependencias.** Son cadenas de texto. Añadirlas a `Cargo.toml` sería un paso aparte y no lo hace este paquete.
- **Usar `String` cuando basta `&'static str`.** Para textos fijos, la referencia estática evita asignaciones y simplifica el struct.
- **Mezclar lógica y formato.** Si imprimes dentro de `recomendar`, reutilizar los datos en otro formato se vuelve incómodo.
- **Pensar que un dominio "siempre" usa lo mismo.** Las listas son un resumen didáctico, no una regla universal; el ecosistema cambia con el tiempo.
- **Confundir `no_std` con un crate.** En el texto aparece como característica del entorno embedded, no como dependencia instalada.
