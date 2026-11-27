# Sección 5.5 — Pattern matching con `match`

## ¿De qué trata este paquete?

`match` es mucho más que un `switch`: compara un valor contra patrones, extrae los datos que
contiene y obliga a cubrir todos los casos posibles. Es la herramienta natural para trabajar con
enums.

Este paquete define un enum `Comando` con tres variantes (una con `String`, otra con dos `i32` y
una simple) y usa `match` para ejecutar la acción correspondiente a cada una.

## Conceptos clave

- **Patrón y rama.** Cada brazo tiene la forma `patron => expresion`. El primero que coincide se
  ejecuta y los demás se ignoran.

  ```rust
  match numero {
      0 => println!("cero"),
      1..=9 => println!("un dígito"),
      _ => println!("otro"),
  }
  ```

- **Desestructuración.** El patrón puede abrir un struct, un enum o una tupla y ligar sus partes a
  variables.

  ```rust
  let (x, y) = (3, 4);
  let Comando::Sumar(a, b) = comando else { return };
  ```

- **Exhaustividad.** El compilador conoce todas las variantes y exige una rama para cada una. Si
  falta alguna, el programa no compila.

- **El comodín `_`.** Cubre lo que no interesa de forma explícita, pero úsalo con cuidado: oculta
  casos nuevos si el enum crece.

- **`match` es una expresión.** Devuelve un valor, siempre que todas las ramas devuelvan el mismo
  tipo.

  ```rust
  let texto = match activo { true => "sí", false => "no" };
  ```

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `pattern_matching_match`, versión `0.1.0`, edición `2021`, sin
dependencias externas. Todo el código está en `src/main.rs`.

Primero se define el enum con datos distintos por variante:

```rust
enum Comando {
    Saludar(String),
    Sumar(i32, i32),
    Salir,
}
```

La función `ejecutar` recibe el comando **por valor** (lo consume) y hace `match` sobre él. Cada
patrón desestructura lo que necesita:

```rust
fn ejecutar(comando: Comando) {
    match comando {
        Comando::Saludar(nombre) => {
            println!("Hola, {nombre}");
        }
        Comando::Sumar(a, b) => {
            println!("Resultado de la suma: {}", a + b);
        }
        Comando::Salir => {
            println!("Finalizando ejecución.");
        }
    }
}
```

- `Saludar(nombre)` extrae el `String` y lo imprime.
- `Sumar(a, b)` extrae los dos enteros y calcula la suma directamente en el `println!`.
- `Salir` no lleva datos, así que el patrón es solo la ruta de la variante.

En `main` se construyen las tres variantes y se pasan una por una. Como `ejecutar` toma propiedad
del comando, cada valor se usa una sola vez:

```rust
let accion_2 = Comando::Sumar(8, 12);
ejecutar(accion_2);
```

No hay rama `_` porque las tres variantes están cubiertas; si mañana se agrega
`Comando::SalirConError(String)`, el compilador señalará el `match` incompleto y evitará un olvido.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta:
   ```bash
   cargo run -p pattern_matching_match
   ```
3. Salida esperada:
   ```text
   Hola, Maeva
   Resultado de la suma: 20
   Finalizando ejecución.
   ```
4. Para comprobar solo la compilación:
   ```bash
   cargo check -p pattern_matching_match
   ```

El ejercicio autónomo propone un enum `Mensaje` con `Texto(String)`, `Numero(i32)` y `Vacio`, una
función que lo describa con `match` y un comentario sobre qué significa que `match` sea exhaustivo.

## Errores comunes y puntos a tener en cuenta

- **Olvidar una variante.** Aparece `non-exhaustive patterns`; agrega la rama que falta en lugar de
  taparla con `_` sin pensar.
- **Usar el valor después del `match`.** Si el patrón mueve un `String` (por ejemplo
  `Saludar(nombre)`), el enum queda parcialmente movido; haz `match &comando` si necesitas conservarlo.
- **Patrones con tipos incompatibles.** `Comando::Sumar(a, b)` espera dos campos; escribir
  `Comando::Sumar(a)` no compila.
- **Ramas con tipos distintos cuando usas `match` como expresión.** Si una rama devuelve `i32` y
  otra `()`, el compilador no puede unificar el resultado.
- **Confundir `|` con `||`.** En patrones, `|` combina alternativas: `1 | 2 => ...`.
- **Poner el comodín demasiado pronto.** Un `_` al inicio vuelve inalcanzables las ramas
  posteriores y el compilador lo advierte.
