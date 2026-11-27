# Sección 6.7 — Lifetimes a fondo

## ¿De qué trata este paquete?

Un lifetime (tiempo de vida) es una garantía de que una referencia no apunta a
datos que ya fueron liberados. El compilador casi siempre los infiere, pero
cuando una función devuelve una referencia o un `struct` guarda referencias, a
veces hay que declararlos.

Aquí se combinan lifetimes con `structs`, bloques `impl` y funciones. La meta
no es pelear con la sintaxis, sino expresar **cuánto vive** cada referencia y
evitar tomar ownership de más.

## Conceptos clave

**1. Anotación `'a`.** No cambia cuánto vive nada; describe una relación: "esta
referencia vive al menos tanto como `'a`".

`fn primero<'a>(a: &'a str, b: &'a str) -> &'a str { a }`

**2. Struct con referencias.** Si un campo es `&str`, el `struct` no puede
vivir más que el texto al que apunta. Por eso lleva un parámetro de lifetime:
`struct Reporte<'a> { titulo: &'a str }`.

**3. `impl<'a>`.** El bloque de implementación debe declarar el mismo lifetime
para poder usarlo en los métodos y en los tipos de retorno.

`impl<'a> Reporte<'a> { ... }`

**4. Elisión de lifetimes.** En métodos como `fn titulo(&self) -> &str` el
compilador aplica reglas y no hace falta escribir `'a`; aquí se escribe para
dejar explícita la relación.

**5. Un solo lifetime para dos entradas.** Si una función recibe dos `&'a str`
y devuelve `&'a str`, promete que el resultado vive tanto como la más corta.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `lifetimes_profundos`, edición 2021, sin
dependencias. Todo el ejemplo está en `src/main.rs`.

El `struct Reporte` guarda dos referencias, no `String`s. Esto evita copiar el
texto: el reporte solo "mira" datos que ya existen en otro sitio:

```rust
struct Reporte<'a> {
    titulo: &'a str,
    contenido: &'a str,
}
```

El bloque `impl<'a>` declara el lifetime y lo usa en el constructor. `nuevo`
recibe dos `&'a str` y construye el `Reporte` sin copiar:

```rust
impl<'a> Reporte<'a> {
    fn nuevo(titulo: &'a str, contenido: &'a str) -> Self {
        Self { titulo, contenido }
    }
}
```

`titulo()` devuelve `&'a str` directamente. `primer_parrafo()` divide el
contenido por dobles saltos de línea con `split("\n\n").next()` y toma el
primer trozo; si no hay separador, `unwrap_or(self.contenido)` usa el texto
completo como respaldo.

La función libre `elegir_contenido_mas_largo` recibe dos referencias con el
mismo lifetime y devuelve la de mayor longitud. El `'a` compartido es lo que
permite devolver cualquiera de las dos:

```rust
fn elegir_contenido_mas_largo<'a>(primero: &'a str, segundo: &'a str) -> &'a str {
    if primero.len() >= segundo.len() { primero } else { segundo }
}
```

En `main` se crean los `String` dueños y se pasan como `&str` al reporte. Los
`String` deben vivir más que `reporte`, y así ocurre porque se declaran antes:

```rust
let titulo = String::from("Reporte de aprendizaje");
let contenido = String::from("Rust permite expresar relaciones entre referencias.\n\nEso ayuda a evitar referencias inválidas.");

let reporte = Reporte::nuevo(titulo.as_str(), contenido.as_str());

println!("Título: {}", reporte.titulo());
println!("Primer párrafo: {}", reporte.primer_parrafo());
```

Finalmente se compara el primer párrafo con un literal y se imprime el más
largo. Como el párrafo es más largo que `"Resumen breve"`, gana el primero:

```rust
let alternativa = "Resumen breve";
let elegido = elegir_contenido_mas_largo(reporte.primer_parrafo(), alternativa);

println!("Contenido elegido: {elegido}");
```

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p lifetimes_profundos
```

Salida esperada:

```text
Título: Reporte de aprendizaje
Primer párrafo: Rust permite expresar relaciones entre referencias.
Contenido elegido: Rust permite expresar relaciones entre referencias.
```

3. Verifica la compilación sin ejecutar: `cargo check -p lifetimes_profundos`.

## Errores comunes y puntos a tener en cuenta

- **Devolver una referencia a un local.** Si creas un `String` dentro de una
  función y devuelves `&str` hacia él, no compila: el dato muere al salir.
- **Olvidar el lifetime en el `impl`.** `impl Reporte<'a>` sin declarar `<'a>`
  produce un error de lifetime no definido.
- **Pensar que `'a` alarga la vida.** Solo describe una relación; no reserva
  memoria ni evita que el dueño se libere.
- **Elegir mal el lifetime de retorno.** Si devuelves `&'a str` pero el dato
  depende de `&self`, puede que necesites otro lifetime.
