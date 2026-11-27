# Sección 2.4 — Funciones en Rust

## ¿De qué trata este paquete?

Una función es un bloque de código con nombre que puedes reutilizar. En Rust las funciones son explícitas: cada parámetro declara su tipo, y el valor de retorno se anota después de `->`. A cambio de ese rigor, el compilador puede verificar que siempre devuelves lo que prometes.

Este paquete crea funciones pequeñas con distintas formas: una que solo imprime, otras que calculan y devuelven números, y otras que devuelven texto según una condición.

## Conceptos clave

### Declaración y llamada

```rust
fn saludar(nombre: &str) {
    println!("Hola, {nombre}");
}

saludar("Lore"); // llamada
```

`fn` inicia la declaración. El nombre va en `snake_case` y los paréntesis contienen los parámetros.

### Parámetros con tipo obligatorio

```rust
fn calcular_doble(numero: i32) -> i32 {
    numero * 2
}
```

A diferencia de las variables, aquí no hay inferencia: `numero: i32` es obligatorio. El `-> i32` indica que la función entrega un `i32`.

### Expresión final sin `;`

```rust
fn calcular_area_rectangulo(base: u32, altura: u32) -> u32 {
    base * altura
}
```

La última línea sin punto y coma es el valor de retorno. Si le agregas `;`, la función devolvería `()` y el compilador se quejaría por el tipo declarado.

### Retorno temprano con `return`

```rust
fn contar(...) -> u8 {
    return 3;
}
```

También existe `return`, útil para salir antes, aunque el estilo idiomático prefiere la expresión final. En este paquete no se usa, pero conviene conocerlo.

### Funciones que devuelven `&'static str`

```rust
fn evaluar_aprobacion(promedio: f64) -> &'static str {
    if promedio >= 70.0 { "Aprobado" } else { "No aprobado" }
}
```

El `if` es una expresión y devuelve un texto literal que vive toda la ejecución (`'static`).

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Declara `name = "funciones"`, versión `0.1.0` y edición `2021`; paquete binario sin dependencias.

### `src/main.rs`

El archivo declara siete funciones antes de `main`:

1. `saludar(nombre: &str)`: no devuelve nada; solo imprime un saludo. Recibe un préstamo de texto, por eso el `&`.
2. `calcular_area_rectangulo(base: u32, altura: u32) -> u32`: multiplica y devuelve sin `return` ni `;`.
3. `convertir_celsius_a_fahrenheit(celsius: f64) -> f64`:

   ```rust
   (celsius * 9.0 / 5.0) + 32.0
   ```

   Los literales llevan `.0` para operar en coma flotante.

4. `evaluar_aprobacion(promedio: f64) -> &'static str`: usa un `if` como expresión final.
5. `calcular_doble(numero: i32) -> i32`: versión mínima de una función pura.
6. `calcular_promedio(valor: f64, valor2: f64, valor3: f64) -> f64`: suma tres notas y divide entre `3.0`.
7. `obtener_estado(estado: f64) -> &'static str`: usa `if / else if / else` para clasificar en tres niveles.

En `main` se llama a cada una y se imprime el resultado:

```rust
let area = calcular_area_rectangulo(8, 5);
println!("Área del rectángulo: {area}");
```

Los argumentos `8` y `5` se infieren como `u32` porque así lo pide la firma. Lo mismo ocurre con `25.0`, `86.5`, `132` y las tres notas del promedio. Al final se pide `obtener_estado(50.5)`, que cae en la rama `"Regular"`.

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace**:

```bash
cargo run -p funciones
```

Salida esperada:

```text
Hola, Lore. Bienvenida al bloque de funciones.
Área del rectángulo: 40
25 grados Celsius equivalen a 77 grados Fahrenheit
Resultado del estudiante: Aprobado
El doble de 132 es 264
El promedio es 61.93333333333334
El estado es Regular
```

Para revisar sin ejecutar:

```bash
cargo check -p funciones
```

## Errores comunes y puntos a tener en cuenta

- **Olvidar el `;` final o ponerlo de más**: sin `;` la línea es el valor de retorno; con `;` devuelve `()` y choca con el tipo declarado.
- **Omitir el tipo de un parámetro**: Rust no lo infiere en firmas de funciones; hay que escribirlo.
- **Declarar un retorno y no devolver nada**: si anotas `-> u32` pero el cuerpo termina en `println!`, el error de tipos es inmediato.
- **Usar `return` con `;` innecesariamente**: funciona, pero el estilo de Rust prefiere la expresión final.
- **Confundir `i32` con `f64`**: `calcular_doble(2.5)` no compila; cada función exige el tipo exacto de su firma.
- **Nombrar funciones en `camelCase`**: la convención de Rust es `snake_case` (`calcular_promedio`, no `calcularPromedio`).
