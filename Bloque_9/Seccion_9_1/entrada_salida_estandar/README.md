# Sección 9.1 — Entrada y salida estándar

## ¿De qué trata este paquete?

Casi todos los programas de terminal usan tres canales: **stdin** (lo que leen), **stdout** (resultados normales) y **stderr** (errores y advertencias). Este paquete pide un nombre y una edad, valida la edad y muestra un resumen.

La idea central es que la entrada llega como texto aunque represente un número: hay que limpiarla (`trim`) y convertirla (`parse`), decidiendo qué hacer cuando la conversión falla.

## Conceptos clave

**1. `read_line` lee de stdin.** Agrega el texto a un `String` e incluye el salto de línea final: `io::stdin().read_line(&mut entrada)?;`

**2. `trim` limpia espacios y saltos.** Sin esto, el `\n` se cuela en el nombre y rompe el `parse`: `entrada.trim()`.

**3. `flush` tras un `print!` sin salto.** Vacía el buffer para que el mensaje se vea antes de esperar la entrada.

```rust
print!("Escribe tu nombre: ");
io::stdout().flush()?;
```

**4. `parse` convierte texto a número y puede fallar.** Devuelve `Result`, así el fallo se maneja sin romper el programa: `"30".parse::<u8>()`.

**5. `println!` vs `eprintln!`.** stdout para resultados y stderr para avisos, de modo que se puedan separar al redirigir.

## ¿Cómo funciona el código de este paquete?

`Cargo.toml` declara el paquete `entrada_salida_estandar` (edición 2021, sin dependencias). Todo ocurre en `src/main.rs`, que importa las piezas de E/S:

```rust
use std::io::{self, Write};
```

`leer_linea` concentra el patrón “mostrar pregunta, leer respuesta, limpiar”:

```rust
fn leer_linea(mensaje: &str) -> io::Result<String> {
    print!("{mensaje}");
    io::stdout().flush()?;

    let mut entrada = String::new();
    io::stdin().read_line(&mut entrada)?;

    Ok(entrada.trim().to_string())
}
```

- `print!` no agrega salto de línea, por eso el cursor queda junto al mensaje.
- `flush()?` muestra el texto antes de bloquearse esperando al usuario.
- El `?` propaga cualquier error de E/S hacia quien llamó la función.

`main` también devuelve `io::Result<()>`, lo que permite usar `?` en las dos lecturas:

```rust
let nombre = leer_linea("Escribe tu nombre: ")?;
let edad_texto = leer_linea("Escribe tu edad: ")?;
```

La edad se convierte con `match`, y el error no aborta: se avisa por stderr y se usa `0` como valor temporal.

```rust
let edad = match edad_texto.parse::<u8>() {
    Ok(valor) => valor,
    Err(_) => {
        eprintln!("La edad ingresada no es válida. Se usará 0 como valor temporal.");
        0
    }
};
```

Al final se imprime el resumen, capturando variables directamente en el formato:

```rust
println!("Nombre: {nombre}");
println!("Edad: {edad}");
println!("Mensaje formateado: {nombre} tiene {edad} años.");
```

El bloque de comentarios final propone un ejercicio: crear `leer_dato`, pedir ciudad y lenguaje favorito y advertir con `eprintln!` si algún dato queda vacío.

## Cómo ejecutarlo paso a paso

Desde la raíz del workspace `CursoRust`.

1. Ejecución interactiva (nombre, Enter, edad, Enter):

```bash
cargo run -p entrada_salida_estandar
```

2. Ejecución no interactiva pasando la entrada por stdin:

```bash
printf 'Ana\n30\n' | cargo run -p entrada_salida_estandar
```

Salida esperada (los prompts quedan en la misma línea porque no llevan `\n`):

```text
Escribe tu nombre: Escribe tu edad: Resumen del registro
Nombre: Ana
Edad: 30
Mensaje formateado: Ana tiene 30 años.
```

3. Camino de error con una edad no numérica:

```bash
printf 'Ana\nveinte\n' | cargo run -p entrada_salida_estandar
```

```text
La edad ingresada no es válida. Se usará 0 como valor temporal.
Edad: 0
```

## Errores comunes y puntos a tener en cuenta

- **Olvidar `flush`**: el prompt puede no verse antes de que el programa espere.
- **No usar `trim`**: el `\n` de `read_line` se cuela en el nombre y en el `parse`.
- **`parse::<u8>` limita el rango**: valores mayores a 255 o negativos caen en el aviso de error.
- **No se valida el nombre vacío**: pulsar Enter guarda una cadena vacía.
- **stdout y stderr son distintos**: al redirigir con `>` solo capturas stdout; los avisos siguen en pantalla salvo que uses `2>`.
