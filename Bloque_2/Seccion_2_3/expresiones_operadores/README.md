# Sección 2.3 — Expresiones, sentencias y operadores

## ¿De qué trata este paquete?

Rust distingue entre **sentencias** (órdenes que ejecutan algo pero no devuelven un valor útil) y **expresiones** (código que se evalúa y produce un valor). Entender esa diferencia es clave, porque en Rust casi todo es una expresión: un bloque `{}`, un `if`, una suma.

Este paquete practica esa idea mientras repasa los operadores aritméticos, relacionales, lógicos y de asignación. El objetivo es que veas cómo un cálculo se puede guardar directamente en una variable.

## Conceptos clave

### Sentencia vs. expresión

```rust
let edad = 22;  // sentencia: no devuelve nada asignable
5 + 3           // expresión: vale 8
```

Una sentencia termina en `;`. Una expresión no lleva `;` cuando quieres usar su valor.

### Operadores aritméticos

```rust
let suma = 10 + 5;
let residuo = 10 % 3;
```

`+`, `-`, `*`, `/` y `%`. Con enteros, `/` descarta la parte decimal: `10 / 5` da `2`, y `7 / 2` daría `3`.

### Operadores relacionales y lógicos

```rust
let es_mayor = edad >= 18;
let puede_entrar = es_mayor && true;
```

Las comparaciones (`==`, `!=`, `>`, `<`, `>=`, `<=`) producen `bool`. Se combinan con `&&` (y), `||` (o) y `!` (no).

### Operadores de asignación compuesta

```rust
puntos += 5;  // equivalente a puntos = puntos + 5
puntos *= 2;  // equivalente a puntos = puntos * 2
```

Requieren que la variable sea `mut`, porque modifican su valor.

### Bloques e `if` como expresiones

```rust
let mensaje = {
    if puntos >= 20 { "Meta alcanzada" } else { "Meta pendiente" }
};
```

Un bloque devuelve el valor de su última expresión (sin `;`). Si ambas ramas del `if` producen el mismo tipo, todo el `if` es una expresión asignable.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Declara `name = "expresiones_operadores"`, versión `0.1.0` y edición `2021`; paquete binario sin dependencias.

### `src/main.rs`

1. **Aritmética básica**: cinco variables con `+`, `-`, `*`, `/` y `%`. Por eso la salida muestra `División: 2` y `Residuo: 1` (la división entera no conserva decimales).
2. **Comparación y lógica**: `edad = 20`, `es_mayor_de_edad = edad >= 18` y `puede_entrar = es_mayor_de_edad && tiene_identificacion`. Cada comparación ya es un `bool`; no hace falta envolverla en un `if` para guardarla.
3. **Asignación compuesta**: `let mut puntos = 10;` seguido de `puntos += 5;` y `puntos *= 2;`. `puntos` pasa por `15` y termina en `30`.
4. **Bloque como expresión**:

   ```rust
   let mensaje = {
       let puntos_minimos = 20;
       if puntos >= puntos_minimos { "Meta alcanzada" } else { "Meta pendiente" }
   };
   ```

   El bloque declara una variable local, evalúa el `if` y entrega el `&str` resultante. Como `puntos` es `30`, el mensaje es `"Meta alcanzada"`.
5. **Área y condiciones encadenadas**: con `base = 10` y `altura = 5`, `area` vale `50`. Luego se calculan `es_mayor = area >= 50` y `condicion = area <= 0`.
6. **Segundo bloque expresivo**: `new_mensaje` usa `if / else if / else` sin punto y coma final para elegir entre tres textos. Como `es_mayor` es `true`, se imprime `"el area es igual o mayor a 50"`.

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace**:

```bash
cargo run -p expresiones_operadores
```

Salida esperada:

```text
Suma: 15
Resta: 5
Multiplicación: 50
División: 2
Residuo: 1
¿Es mayor de edad?: true
¿Puede entrar?: true
Puntos finales: 30
Resultado: Meta alcanzada
Resultado del Area: 50
Mensaje: el area es igual o mayor a 50
```

Para revisar sin ejecutar:

```bash
cargo check -p expresiones_operadores
```

## Errores comunes y puntos a tener en cuenta

- **Poner `;` al final de un bloque que quieres devolver**: `{ x + 1; }` devuelve `()`, no el número. Es una fuente típica de errores de tipo.
- **Usar `=` en lugar de `==`**: `if x = 5` no compila; la comparación es `==`.
- **Esperar decimales en una división entera**: `10 / 3` da `3`. Usa `10.0 / 3.0` o convierte los tipos.
- **Mezclar tipos en una operación**: no se puede sumar `i32` con `f64`; hay que convertir explícitamente con `as` o usar literales del mismo tipo.
- **Ramificar con tipos distintos**: un `if` usado como expresión exige que todas las ramas devuelvan el mismo tipo.
- **Olvidar `mut` con `+=` o `*=`**: la asignación compuesta modifica la variable y necesita mutabilidad.
