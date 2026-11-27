# Sección 12.6 — Ruta de especialización después del curso

## ¿De qué trata este paquete?

Terminar un curso de Rust no significa saberlo todo: significa tener una base para elegir hacia dónde seguir. Este paquete propone cinco rutas de especialización según el perfil del estudiante: backend, sistemas, embedded, WebAssembly y herramientas CLI.

Para cada perfil muestra un nombre de ruta, los temas que conviene estudiar y un proyecto práctico. No hay entrada de usuario ni menú interactivo: `main` imprime las cinco rutas en un orden fijo, separadas por `---`, para que sirvan como mapa de referencia.

## Conceptos clave

**1. `enum` para representar perfiles.** Cada variante es una opción cerrada del dominio. Añadir un perfil nuevo obliga a actualizar el `match`, lo que actúa como lista de comprobación:

```rust
enum Perfil { Backend, Sistemas, Embedded, WebAssembly, HerramientasCli }
```

**2. `struct` para agrupar datos relacionados.** `Ruta` reúne tres campos que siempre se usan juntos: nombre, temas y proyecto. Es más claro que devolver una tupla de tres elementos.

**3. `match` exhaustivo como tabla de rutas.** `ruta_para` transforma un `Perfil` en una `Ruta`. El compilador garantiza que ningún perfil quede sin respuesta.

**4. Textos estáticos (`&'static str` y slices).** Los nombres, temas y proyectos son literales conocidos en compilación. No se asigna memoria dinámica ni se copian cadenas.

```rust
struct Ruta {
    nombre: &'static str,
    temas: &'static [&'static str],
    proyecto: &'static str,
}
```

**5. Funciones pequeñas y enfocadas.** Una función decide la ruta y otra la imprime. Esa separación permite reutilizar los datos sin depender del formato de salida.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `ruta_especializacion`, edición 2021, sin dependencias. Todo está en `main.rs`. El enum `Perfil` enumera cinco variantes: `Backend`, `Sistemas`, `Embedded`, `WebAssembly` y `HerramientasCli`.

El struct `Ruta` contiene los tres datos que se imprimirán:

```rust
struct Ruta {
    nombre: &'static str,
    temas: &'static [&'static str],
    proyecto: &'static str,
}
```

La función `ruta_para` hace `match` y devuelve una `Ruta` por cada perfil. Por ejemplo, backend propone Tokio, APIs HTTP, bases de datos y observabilidad:

```rust
Perfil::Backend => Ruta {
    nombre: "Rust para backend",
    temas: &["Tokio", "APIs HTTP", "bases de datos", "observabilidad"],
    proyecto: "Construir una API con autenticación y persistencia",
},
```

Sistemas se orienta a memoria, `unsafe` controlado, FFI y profiling:

```rust
Perfil::Sistemas => Ruta {
    nombre: "Rust de sistemas",
    temas: &["memoria", "unsafe controlado", "FFI", "profiling"],
    proyecto: "Crear una librería que procese archivos binarios",
},
```

Las tres restantes siguen el mismo patrón: embedded (`no_std`, periféricos, HALs, tiempo real), WebAssembly (`wasm-bindgen`, `wasm-pack`, interoperabilidad con JS, tamaño de binario) y herramientas CLI (`clap`, configuración, testing, distribución).

`imprimir_ruta` obtiene la ruta y la presenta en tres líneas. `join(", ")` une los temas en una cadena legible:

```rust
fn imprimir_ruta(perfil: Perfil) {
    let ruta = ruta_para(perfil);

    println!("Ruta sugerida: {}", ruta.nombre);
    println!("Temas a estudiar: {}", ruta.temas.join(", "));
    println!("Proyecto recomendado: {}", ruta.proyecto);
}
```

Finalmente, `main` llama a `imprimir_ruta` para los cinco perfiles, con `println!("---")` entre cada uno. No se lee ningún argumento: la salida es siempre la misma.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p ruta_especializacion
```

Salida esperada (resumida):

```text
Ruta sugerida: Rust para backend
Temas a estudiar: Tokio, APIs HTTP, bases de datos, observabilidad
Proyecto recomendado: Construir una API con autenticación y persistencia
---
Ruta sugerida: Rust de sistemas
Temas a estudiar: memoria, unsafe controlado, FFI, profiling
Proyecto recomendado: Crear una librería que procese archivos binarios
---
Ruta sugerida: Rust embedded
Temas a estudiar: no_std, periféricos, HALs, tiempo real
Proyecto recomendado: Leer sensores y reportar mediciones
---
Ruta sugerida: Rust y WebAssembly
Temas a estudiar: wasm-bindgen, wasm-pack, interoperabilidad con JS, tamaño de binario
Proyecto recomendado: Crear un módulo Wasm para procesamiento de datos en navegador
---
Ruta sugerida: Herramientas CLI profesionales
Temas a estudiar: clap, configuración, testing, distribución
Proyecto recomendado: Crear una utilidad CLI con subcomandos y archivos de configuración
```

Para comprobar la compilación:

```bash
cargo check -p ruta_especializacion
```

El ejercicio del código propone añadir `Perfil::Seguridad` con temas como análisis de binarios, fuzzing y auditoría de dependencias; al agregarlo, el `match` te obligará a completar su ruta.

## Errores comunes y puntos a tener en cuenta

- **Añadir una variante y olvidar su rama.** El `match` deja de compilar; es una red de seguridad, no un obstáculo.
- **Usar `String` para textos fijos.** Con `&'static str` basta y evita asignaciones innecesarias.
- **Mezclar la impresión con la selección de ruta.** Mantén `ruta_para` pura y deja el formato en `imprimir_ruta`.
- **Interpretar las rutas como un temario completo.** Son sugerencias breves; profundizar en cada tema requiere práctica y documentación adicional.
- **Pensar que el programa lee el perfil del usuario.** Los cinco perfiles están escritos directamente en `main`; no hay argumentos ni entrada por teclado.
- **Olvidar que `temas` es un slice prestado.** No necesitas `Vec`; si quisieras modificar la lista en ejecución, sí tendrías que cambiar el tipo.
