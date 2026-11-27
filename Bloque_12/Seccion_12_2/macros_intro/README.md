# Sección 12.2 — Introducción a las macros con `macro_rules!`

## ¿De qué trata este paquete?

Una macro es una pieza de código que **genera código** durante la compilación. Es parecida a una función, pero trabaja con la estructura del código fuente, no con valores ya calculados. Por eso `println!`, `vec!` y `format!` llevan `!`: no son funciones, son macros.

Este paquete usa esas tres macros de la biblioteca estándar y define dos macros declarativas propias: una que construye un saludo y otra que recorre una lista de pasos, los imprime numerados y devuelve el total. El objetivo es ver el patrón básico de `macro_rules!` sin entrar todavía en macros procedimentales.

## Conceptos clave

**1. Expansión en tiempo de compilación.** La macro se sustituye por código antes de que el programa se compile del todo. No hay una llamada en tiempo de ejecución a la "macro"; hay código generado.

**2. Macros declarativas con `macro_rules!`.** Se definen por patrones. Cuando la llamada coincide con un patrón, se genera el bloque correspondiente:

```rust
macro_rules! saludar {
    ($nombre:expr) => {
        format!("Hola, {}", $nombre)
    };
}
```

**3. Fragmentos con `$nombre:expr`.** `expr` exige una expresión; también existen `ident`, `ty`, `pat`, `literal`, etc. El fragmento se reutiliza dentro del cuerpo con `$nombre`.

**4. Repetición con `$( ... ),+`.** Permite aceptar uno o más elementos separados por comas. Un `$(,)?` final hace opcional la coma de cierre:

```rust
macro_rules! lista {
    ($($x:expr),+ $(,)?) => { vec![$($x),+] };
}
```

**5. Macros declarativas vs. procedimentales.** `macro_rules!` es declarativa: describes patrones. Las macros procedimentales (`#[derive(...)]`, macros de atributo o de función) se escriben en un crate aparte y operan sobre tokens; **este paquete no usa ninguna**. Aquí solo hay `macro_rules!` y macros de la std.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` define `macros_intro`, edición 2021, sin dependencias. Todo ocurre en `main.rs`.

La primera macro recibe dos expresiones y devuelve un `String` usando `format!`:

```rust
macro_rules! crear_mensaje {
    ($nombre:expr, $tema:expr) => {
        format!("Hola, {}. Hoy practicaremos {}.", $nombre, $tema)
    };
}
```

Al llamarla con `crear_mensaje!("Ana", "macros en Rust")`, el compilador sustituye la llamada por el `format!` con esos valores. El resultado se guarda en `mensaje` y se imprime con `println!`.

La segunda macro es más interesante porque usa repetición:

```rust
macro_rules! registrar_pasos {
    ($($paso:expr),+ $(,)?) => {{
        let mut contador = 0;

        $(
            contador += 1;
            println!("Paso {}: {}", contador, $paso);
        )+

        contador
    }};
}
```

Las llaves dobles `{{ ... }}` producen un bloque de código. Dentro, `$( ... )+` repite el cuerpo una vez por cada expresión recibida. El bloque termina con `contador`, así que la macro **devuelve un valor**. La coma final opcional permite escribir la última llamada con o sin coma.

En `main` se ve el uso de las macros estándar y de las propias:

```rust
let temas = vec!["smart pointers", "macros", "unsafe"];
println!("Temas del bloque: {temas:?}");

let mensaje = crear_mensaje!("Ana", "macros en Rust");
println!("{mensaje}");

let total_pasos = registrar_pasos!(
    "Identificar repetición",
    "Crear una regla macro",
    "Usar la macro con distintos argumentos",
);
```

`registrar_pasos!` imprime cada paso y retorna `3`, que se guarda en `total_pasos`. Observa que la macro puede ejecutar varias sentencias y, aun así, evaluarse como expresión gracias al bloque final.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace (`CursoRust`):

```bash
cargo run -p macros_intro
```

Salida esperada:

```text
Temas del bloque: ["smart pointers", "macros", "unsafe"]
Hola, Ana. Hoy practicaremos macros en Rust.
Paso 1: Identificar repetición
Paso 2: Crear una regla macro
Paso 3: Usar la macro con distintos argumentos
Total de pasos registrados: 3
```

Para revisar solo la compilación:

```bash
cargo check -p macros_intro
```

No hay tests. Un buen experimento es añadir o quitar argumentos en `registrar_pasos!`: con cero argumentos ya no coincide con `+` y el compilador señala que ninguna regla aplica.

## Errores comunes y puntos a tener en cuenta

- **Poner `;` de más en la regla.** La macro se invoca como expresión; un punto y coma extra dentro del bloque puede cambiar el valor devuelto.
- **Confundir macro con función.** Una función recibe valores en ejecución; una macro recibe tokens y genera código. No puede usar `return` como una función normal.
- **Olvidar el `!`.** `vec![...]` y `println!(...)` son macros; escribirlas sin `!` da error.
- **Patrones demasiado estrictos.** `$($paso:expr),+` exige comas entre elementos; si quieres otro separador, debes indicarlo en el patrón.
- **Esperar mensajes de error perfectos.** Los errores dentro de una macro pueden apuntar a la llamada y no a la línea exacta; simplifica la macro para depurar.
- **Creer que aquí hay macros procedimentales.** Este paquete solo usa `macro_rules!`; `derive`, atributos y macros de función quedan fuera de su alcance.
