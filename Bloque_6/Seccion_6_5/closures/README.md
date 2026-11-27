# Sección 6.5 — Closures

## ¿De qué trata este paquete?

Una closure es una función pequeña y anónima que puedes guardar en una
variable, pasar como argumento o devolver. Su superpoder es que **captura el
entorno**: recuerda valores externos sin que se los pases como parámetro.

Sirven para operaciones cortas y se usan muchísimo con iteradores (`filter`,
`map`), como se ve al final.

## Conceptos clave

**1. Sintaxis.** Barras verticales y una expresión como cuerpo; los tipos
suelen inferirse: `let sumar_uno = |numero: i32| numero + 1;`.

**2. Captura del entorno.** La closure puede leer variables de fuera. Aquí
`factor` se captura por referencia porque solo se lee:

```rust
let factor = 3;
let multiplicar = |numero: i32| numero * factor;
```

**3. Traits `Fn`, `FnMut` y `FnOnce`.** Describen cómo captura la closure:
solo lectura (`Fn`), mutación (`FnMut`) o consumo (`FnOnce`).

**4. Genérico con bound de closure.** Una función puede recibir cualquier
closure compatible usando un tipo `F` restringido por `Fn`, por ejemplo
`F: Fn(i32) -> i32`.

**5. Closure vs. `fn`.** Una `fn` es nombrada y no captura entorno; una closure
es anónima y sí puede hacerlo.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `closures`, edición 2021, sin dependencias.
Todo vive en `src/main.rs`.

`aplicar_operacion` recibe un `i32` y una operación genérica. El bound
`F: Fn(i32) -> i32` significa: "cualquier cosa invocable que tome un entero y
devuelva un entero":

```rust
fn aplicar_operacion<F>(valor: i32, operacion: F) -> i32
where
    F: Fn(i32) -> i32,
{
    operacion(valor)
}
```

En `main` se crean dos closures guardadas en variables. Una suma y otra
multiplica; sus tipos se infieren de los parámetros anotados:

```rust
let sumar_uno = |numero: i32| numero + 1;
let duplicar = |numero: i32| numero * 2;

println!("5 + 1 = {}", sumar_uno(5));
println!("5 * 2 = {}", duplicar(5));
```

Luego se pasa una closure directamente como argumento, sin nombre. Aquí se ve
la utilidad de `aplicar_operacion`: reutiliza la estructura y cambia solo la
operación:

```rust
let resultado = aplicar_operacion(10, |numero| numero * numero);
println!("10 al cuadrado = {resultado}");
```

El siguiente bloque muestra la captura del entorno. `factor` vive fuera de la
closure, pero esta lo recuerda al ejecutarse:

```rust
let factor = 3;
let multiplicar_por_factor = |numero: i32| numero * factor;

println!("7 por factor = {}", multiplicar_por_factor(7));
```

Por último, se combinan closures con iteradores. `filter` recibe una closure
que decide qué nombres conservar: los que contienen `a` o `A`. `into_iter`
consume el vector de `&str` y `collect` construye el resultado:

```rust
let nombres = vec!["Ana", "Luis", "Sofía"];
let nombres_con_a: Vec<&str> = nombres
    .into_iter()
    .filter(|nombre| nombre.contains('a') || nombre.contains('A'))
    .collect();

println!("Nombres con la letra a: {nombres_con_a:?}");
```

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p closures
```

Salida esperada:

```text
5 + 1 = 6
5 * 2 = 10
10 al cuadrado = 100
7 por factor = 21
Nombres con la letra a: ["Ana", "Sofía"]
```

3. Verifica solo la compilación: `cargo check -p closures`.

## Errores comunes y puntos a tener en cuenta

- **Anotar todos los tipos por costumbre.** En closures suele bastar con
  anotarlos donde el compilador no pueda inferirlos.
- **Mover el entorno sin querer.** Si la closure usa un `String` por valor,
  puede tomarlo; si solo lo lee, lo pide prestado.
- **Usar `FnMut` cuando basta `Fn`.** El bound más restrictivo limita qué
  closures aceptas; empieza por el más permisivo que funcione.
- **Modificar una variable capturada requiere `mut`.** La closure y la variable
  deben poder mutar.
- **Cuidado al devolver closures que capturan referencias locales.** Pueden
  quedar apuntando a datos que ya no existen; ahí entran los lifetimes.
