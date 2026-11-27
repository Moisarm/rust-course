# Sección 6.1 — Funciones y tipos genéricos

## ¿De qué trata este paquete?

Los genéricos permiten escribir una función o un `struct` una sola vez y
usarlo con muchos tipos (`i32`, `&str`, `String`…) sin duplicar lógica. Es como
una llave inglesa que se ajusta a tornillos de distinto tamaño.

No perdemos seguridad: el compilador sabe qué tipo concreto se usa en cada
llamada. El genérico se resuelve al compilar, no en tiempo de ejecución.

## Conceptos clave

**1. Parámetro de tipo `T`.** Un hueco que se rellena con un tipo real. El
nombre es libre; la convención es usar mayúsculas.

```rust
fn identidad<T>(valor: T) -> T {
    valor
}
```

**2. Inferencia de tipos.** Casi nunca escribes `identidad::<i32>(42)`; el
compilador deduce `T` del argumento.

```rust
let numero = identidad(42);        // T = i32
let texto = identidad("hola");     // T = &str
```

**3. Structs genéricos.** Un tipo propio también puede tener un parámetro de
tipo, de modo que el mismo molde sirva para varios contenidos.

```rust
struct Par<T> {
    izquierdo: T,
    derecho: T,
}
```

**4. Monomorfización.** El compilador genera una versión especializada por cada
tipo concreto que uses; por eso los genéricos no cuestan rendimiento.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: paquete `generics`, edición 2021, sin dependencias.
Todo el ejemplo vive en `src/main.rs`.

Se declara el `struct` genérico. `#[derive(Debug)]` permite imprimirlo con
`{:?}`; el `T` significa que ambos campos deben ser del mismo tipo:

```rust
#[derive(Debug)]
struct Par<T> {
    izquierdo: T,
    derecho: T,
}
```

`identidad` devuelve exactamente lo que recibe. Su valor didáctico es mostrar
que `T` aparece en la entrada y en la salida, así que el tipo se conserva:

```rust
fn identidad<T>(valor: T) -> T {
    valor
}
```

`crear_par` construye un `Par<T>` a partir de dos valores del mismo tipo; el
genérico se usa en parámetros y en el retorno:

```rust
fn crear_par<T>(izquierdo: T, derecho: T) -> Par<T> {
    Par { izquierdo, derecho }
}
```

En `main` se prueba con dos tipos. La misma función `identidad` sirve para un
entero y para un `String`; el compilador crea las versiones necesarias:

```rust
let numero = identidad(42);
let texto = identidad(String::from("Rust genérico"));

println!("Número: {numero}");
println!("Texto: {texto}");
```

Luego se crean dos pares: uno numérico y otro con `&str`. Observa que `"hola"`
y `"mundo"` son referencias a texto, no `String`:

```rust
let par_numerico = crear_par(10, 20);
let par_texto = crear_par("hola", "mundo");

println!("Par numérico: {par_numerico:?}");
println!("Par de texto: {par_texto:?}");
```

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete por su nombre:

```bash
cargo run -p generics
```

Salida esperada:

```text
Número: 42
Texto: Rust genérico
Par numérico: Par { izquierdo: 10, derecho: 20 }
Par de texto: Par { izquierdo: "hola", derecho: "mundo" }
```

3. Para verificar solo la compilación: `cargo check -p generics`. Es normal el
aviso `fields izquierdo and derecho are never read`: solo se usan vía `Debug`.

## Errores comunes y puntos a tener en cuenta

- **No mezcles tipos en un mismo `Par`.** `Par { izquierdo: 1, derecho: "dos" }`
  no compila; para tipos distintos usa `Par<T, U>`.
- **El genérico no es "cualquier cosa".** Si llamas a un método dentro de la
  función, el tipo necesita un trait bound que lo garantice (sección 6.3).
- **Cuidado con `String` y `&str`.** `identidad("hola")` devuelve `&str`; si
  necesitas `String`, usa `String::from(...)`.
- **No anotes tipos de más.** Deja trabajar la inferencia; añade turbofish
  (`identidad::<i32>(42)`) solo si hay ambigüedad.
- **El aviso de campos sin leer es esperado** y no indica un error real.
