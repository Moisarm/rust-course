# Sección 2.2 — Tipos de datos en Rust

## ¿De qué trata este paquete?

Todo valor en Rust tiene un tipo, y ese tipo decide cuánto espacio ocupa, qué operaciones acepta y qué valores puede tomar. Aquí se repasan los **tipos escalares** (un solo valor: enteros, flotantes, booleanos y caracteres) y los **tipos compuestos** (varios valores juntos: tuplas y arrays).

El programa declara un ejemplo de cada uno y los imprime, para que veas la sintaxis concreta y la diferencia entre agrupar datos heterogéneos (tupla) y datos del mismo tipo (array).

## Conceptos clave

### Enteros con signo y sin signo

```rust
let edad: u8 = 22;        // sin signo, 0..=255
let temperatura: i32 = -5; // con signo
let poblacion: u64 = 1_000_000; // los _ solo mejoran la lectura
```

`u` significa unsigned (no negativo) e `i` signed (positivo o negativo). El número final indica los bits.

### Flotantes

```rust
let promedio: f64 = 9.75;
let porcentaje: f32 = 87.5;
```

`f64` es el valor por defecto y el más preciso; `f32` ocupa la mitad. Se usan para decimales, no para dinero exacto.

### Booleanos y caracteres

```rust
let activo: bool = true;
let inicial: char = 'R'; // comillas simples, un solo carácter
```

Un `char` es un carácter Unicode (por eso `'ñ'` es válido), no una cadena. Para texto se usan comillas dobles y el tipo `&str`.

### Tuplas

```rust
let estudiante: (&str, u8, f64) = ("Ana", 20, 9.4);
let (nombre, edad, promedio) = estudiante; // desestructuración
```

Agrupan valores de tipos distintos y tienen tamaño fijo. Se accede por posición (`estudiante.0`) o se desestructuran con un patrón.

### Arrays

```rust
let calificaciones: [u8; 4] = [95, 88, 76, 100];
```

Todos los elementos son del mismo tipo y la longitud forma parte del tipo (`[u8; 4]`). Se indexan desde 0.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Declara `name = "tipos_datos"`, versión `0.1.0` y edición `2021`; paquete binario sin dependencias.

### `src/main.rs`

El archivo agrupa las declaraciones por familia:

1. **Enteros**: `edad`, `temperatura` y `poblacion` muestran los sufijos de tipo y el separador `_`.
2. **Flotantes**: `promedio: f64` y `porcentaje: f32`.
3. **Booleanos y caracteres**:

   ```rust
   let inicial: char = 'R'; //con comillas simples es un char, con comillas dobles es string
   let letra_especial: char = 'ñ';
   ```

   El comentario del propio código recuerda la diferencia entre `char` y `&str`.
4. **Tupla y desestructuración**:

   ```rust
   let estudiante: (&str, u8, f64) = ("Ana", 20, 9.4);
   let (nombre, edad_estudiante, promedio_estudiante) = estudiante;
   ```

   El patrón `(a, b, c)` reparte la tupla en tres variables nuevas, que luego se imprimen juntas.
5. **Array**: `calificaciones` tiene cuatro `u8`; se lee `calificaciones[0]` y se consulta `calificaciones.len()`.
6. Después se repiten los conceptos con otros valores: `temperatura: i16`, `precio: f64`, `is_registered` (booleano inferido) y una tupla `producto` de tres tipos. Fíjate en que `nombre` y `precio` se reutilizan al desestructurar `producto`: es shadowing, así que el compilador no se queja.
7. Cierra con `numeros: [u8; 5]` y sus elementos primero y último (`numeros[0]` y `numeros[4]`).

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace**:

```bash
cargo run -p tipos_datos
```

Salida esperada (resumida):

```text
Edad: 22
Temperatura: -5
Población: 1000000
Promedio general: 9.75
Porcentaje: 87.5
¿Curso activo?: true
Inicial del lenguaje: R
Letra especial: ñ
Estudiante: Ana, edad: 20, promedio: 9.4
Primera calificación: 95
Total de calificaciones registradas: 4
Temperatura: -15
precio: 99.99
Está registrado?: false
nombre: Laptop, precio 500, disponible: false
primero: 1, ultimo:5
```

Comprobación rápida del tipado:

```bash
cargo check -p tipos_datos
```

## Errores comunes y puntos a tener en cuenta

- **Mezclar tipos en un array**: `[1, 2.5]` no compila; todos los elementos deben compartir tipo.
- **Usar comillas dobles para un `char`**: `"R"` es `&str`, no `char`; para un carácter usa `'R'`.
- **Salirte del rango de un entero**: asignar `256` a un `u8` es error en compilación para literales y provoca *panic* en desbordamientos en tiempo de ejecución.
- **Desbordar el índice del array**: `numeros[5]` en un array de longitud 5 entra en pánico al ejecutarse.
- **Creer que la tupla se puede recorrer**: no es iterable con `for` directamente; para eso usa un array o accede por posición.
- **Elegir `f32` sin motivo**: para cálculos generales `f64` es la opción por defecto y evita pérdida de precisión.
