# Sección 7.5 — Errores personalizados

## ¿De qué trata este paquete?

Cuando un programa valida datos propios, los errores también son propios. Un `String` con un mensaje funciona al principio, pero no permite distinguir *qué* falló ni reaccionar distinto a cada caso. La solución idiomática es definir un `enum` con una variante por tipo de problema.

Este paquete crea `AppError` para validar un puntaje entre 0 y 100, e implementa `Display`, `Error` y `From` para que encaje con `Result` y con el operador `?` como cualquier error de la biblioteca estándar.

## Conceptos clave

**Enumeración de errores.** Cada variante describe una categoría de fallo, no un mensaje arbitrario.

```rust
enum MiError {
    Vacio,
    FueraDeRango(i32),
}
```

**`fmt::Display`.** Define el texto legible para el usuario. Es lo que se imprime con `{}` y lo que suele esperar `Box<dyn Error>`.

**`std::error::Error`.** Marca el tipo como un error de pleno derecho. Con el cuerpo vacío (`impl Error for MiError {}`) ya basta; habilita el uso en `Result<T, Box<dyn Error>>` y en cadenas de `source()`.

**`From<OtroError>`.** Permite que `?` convierta automáticamente un error ajeno (por ejemplo `ParseIntError`) en tu tipo. Sin esta implementación, `?` no sabría qué variante elegir.

**`return Err(...)` temprano.** Alternativa clara a anidar condicionales: cada regla rota abandona la función al instante.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `errores_personalizados`, edición 2021, sin dependencias. Todo el código está en `src/main.rs`. Se importan tres piezas de la estándar:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
```

El enum guarda datos distintos según la variante. Observa que `NumeroInvalido` envuelve el error original y `FueraDeRango` usa campos con nombre:

```rust
#[derive(Debug)]
enum AppError {
    CampoVacio,
    NumeroInvalido(ParseIntError),
    FueraDeRango { valor: i32, minimo: i32, maximo: i32 },
}
```

`Display` traduce cada variante a un mensaje humano. En `NumeroInvalido` se reutiliza el `Display` del `ParseIntError`:

```rust
AppError::NumeroInvalido(error) => write!(f, "No se pudo convertir el número: {error}"),
AppError::FueraDeRango { valor, minimo, maximo } => {
    write!(f, "El valor {valor} está fuera del rango {minimo}..={maximo}.")
}
```

La implementación de `Error` es intencionadamente vacía; con eso el tipo ya es compatible con el ecosistema:

```rust
impl Error for AppError {}
```

Y la conversión desde el error de parseo es lo que hace posible el `?` dentro de `parsear_puntaje`:

```rust
impl From<ParseIntError> for AppError {
    fn from(error: ParseIntError) -> Self {
        AppError::NumeroInvalido(error)
    }
}
```

La función valida en tres pasos: campo vacío, conversión numérica y rango. El segundo paso usa `?`; los otros dos usan `return Err(...)`:

```rust
let valor = texto.trim().parse::<i32>()?;

if !(0..=100).contains(&valor) {
    return Err(AppError::FueraDeRango { valor, minimo: 0, maximo: 100 });
}
```

En `main` se iteran cuatro entradas: `"95"`, `""`, `"abc"` y `"150"`. Cada una cae en una rama distinta del enum, así que la salida muestra los tres tipos de error y el caso correcto.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace:

```bash
cargo run -p errores_personalizados
```

Salida esperada:

```text
Puntaje válido: 95
Entrada '' inválida: El campo no puede estar vacío.
Entrada 'abc' inválida: No se pudo convertir el número: invalid digit found in string
Entrada '150' inválida: El valor 150 está fuera del rango 0..=100.
```

Para comprobar que compila sin ejecutar:

```bash
cargo check -p errores_personalizados
```

Prueba a añadir `" 100 "` al arreglo para ver que `trim()` acepta espacios; el mensaje del parseo exitoso cambia a `Puntaje válido: 100`.

## Errores comunes y puntos a tener en cuenta

- Deriva `Debug` en tu enum: es requisito de `std::error::Error` y necesario para imprimir con `{:?}`.
- No pongas el mensaje formateado dentro de la variante; guarda los datos y genera el texto en `Display`, así el error sigue siendo estructurado.
- Sin `impl From<ParseIntError>`, el `?` falla con un error de conversión; es el tropiezo más habitual al empezar.
- `impl Error for AppError {}` puede quedarse vacío, pero si envuelves otro error considera implementar `source()`.
- No todas las variantes necesitan datos: `CampoVacio` es una buena señal de que un `match` puede distinguirla sin comparar textos.
- Cuidado con `Display` y `Debug`: `Display` es para personas; `Debug` para diagnóstico. No los mezcles en los mensajes finales.
