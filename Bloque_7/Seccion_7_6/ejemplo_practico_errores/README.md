# Sección 7.6 — Ejemplo práctico: procesar registros con errores robustos

## ¿De qué trata este paquete?

Este es el cierre del bloque: un programa realista que lee un archivo de texto con estudiantes en formato `nombre,calificacion`, valida cada línea y sigue adelante aunque algunas estén mal. No se cae ante un dato corrupto ni descarta el archivo entero: informa la línea problemática y conserva los registros válidos.
Integra lo visto en las secciones anteriores: `Result`, `?`, errores personalizados con `enum`, `Display`, `Error` y `From`. La diferencia es que el error de una línea no detiene el proceso completo.

## Conceptos clave
**Parseo defensivo.** Nunca asumas que un archivo externo tiene el formato esperado. Valida estructura, contenido y rangos por separado.

**`split_once` + `ok_or`.** Convierte un `Option` en `Result` aportando el error adecuado cuando falta el separador.

```rust
let (a, b) = linea.split_once(',').ok_or(MiError::Formato)?;
```

**`?` dentro de una función que devuelve error propio.** Gracias a `From<ParseIntError>`, el fallo de `parse` se transforma en `CalificacionInvalida` sin escribir `match`.

**Errores por elemento vs. error global.** `parsear_registro` falla por una línea; `leer_registros` solo falla si no puede leer el archivo. Esa separación permite continuar procesando.

**`Box<dyn Error>` en `main`.** Permite que el programa devuelva cualquier error de E/S o de parseo sin definir un tipo global nuevo.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `ejemplo_practico_errores`, edición 2021, sin dependencias. Todo está en `src/main.rs`.

Primero se modela el dato válido y las formas de fallar:

```rust
#[derive(Debug)]
struct Registro {
    nombre: String,
    calificacion: u32,
}

#[derive(Debug)]
enum RegistroError {
    FormatoInvalido,
    NombreVacio,
    CalificacionInvalida(ParseIntError),
    CalificacionFueraDeRango(u32),
}
```

`Display` da mensajes claros a cada variante, y `From<ParseIntError>` habilita el `?` del parseo:

```rust
impl From<ParseIntError> for RegistroError {
    fn from(error: ParseIntError) -> Self {
        RegistroError::CalificacionInvalida(error)
    }
}
```

`parsear_registro` divide la línea en dos partes. Si no hay coma, `ok_or` produce `FormatoInvalido`; si el nombre queda vacío, retorna `NombreVacio`; luego convierte la calificación con `?` y comprueba el rango:

```rust
let (nombre, calificacion_texto) = linea
    .split_once(',')
    .ok_or(RegistroError::FormatoInvalido)?;

let nombre = nombre.trim();

if nombre.is_empty() {
    return Err(RegistroError::NombreVacio);
}

let calificacion = calificacion_texto.trim().parse::<u32>()?;

if calificacion > 100 {
    return Err(RegistroError::CalificacionFueraDeRango(calificacion));
}
```

Lo importante está en `leer_registros`: el `?` se usa solo para leer el archivo. Cada línea se procesa con `match`, y un error se imprime sin abortar el bucle:

```rust
for (indice, linea) in contenido.lines().enumerate() {
    match parsear_registro(linea) {
        Ok(registro) => registros.push(registro),
        Err(error) => println!("Línea {} ignorada: {}", indice + 1, error),
    }
}
```

El `indice + 1` muestra la numeración humana de la línea, porque `enumerate` empieza en cero.

Finalmente, `main` escribe el archivo de ejemplo, lo lee y lista los válidos:

```rust
let datos = "Ana,95\nLuis,82\n,70\nSofía,abc\nCarlos,120\nMaría,100";
fs::write("calificaciones.txt", datos)?;

let registros = leer_registros("calificaciones.txt")?;
```

`main` devuelve `Result<(), Box<dyn Error>>`, así que los `?` de escritura y lectura propagan cualquier fallo de E/S. El archivo `calificaciones.txt` se crea en el directorio de trabajo (la raíz del workspace si ejecutas desde allí).

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace:
```bash
cargo run -p ejemplo_practico_errores
```
Salida esperada:
```text
Línea 3 ignorada: El nombre no puede estar vacío.
Línea 4 ignorada: La calificación no es numérica: invalid digit found in string
Línea 5 ignorada: La calificación 120 está fuera del rango 0..=100.
Registros válidos:
Ana obtuvo 95
Luis obtuvo 82
María obtuvo 100
```

Las tres primeras líneas aparecen antes del listado porque se imprimen durante la lectura. Puedes comprobar la compilación con:

```bash
cargo check -p ejemplo_practico_errores
```
Prueba también con tus propios datos: edita la cadena `datos` o el archivo generado `calificaciones.txt` y vuelve a ejecutar.

## Errores comunes y puntos a tener en cuenta

- No uses `unwrap()` línea a línea: un solo dato malo tumbaría todo el archivo. Aquí el `match` interno es la clave de la robustez.
- Recuerda que `lines()` no incluye el salto de línea, pero sí puede devolver líneas vacías; `parsear_registro("")` dará `FormatoInvalido`.
- `split_once` solo separa por la primera coma; si el nombre contuviera comas, el resto quedaría en la calificación y fallaría el parseo.
- Valida el rango después de convertir: `u32` no admite negativos, así que `-5` ya falla en `parse` como `CalificacionInvalida`.
- Distingue errores recuperables por línea de errores globales de E/S; mezclarlos hace imposible decidir si continuar.
- Al devolver `Box<dyn Error>` desde `main`, Rust imprime el `Debug` del error; si quieres mensajes amigables en fallos globales, gestiónalos antes de salir.
