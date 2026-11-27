# Sección 2.6 — Ejemplo práctico: resumen académico

## ¿De qué trata este paquete?

Este es el cierre del Bloque 2: un programa que combina todo lo anterior —constantes, variables, tipos, funciones, condicionales y ciclos— para resolver un caso pequeño pero completo. Toma cinco calificaciones de un estudiante, calcula el promedio y emite un resumen con estado y comentario.

Sirve como plantilla mental: separar los datos en `main`, mover los cálculos a funciones y usar constantes para los umbrales que no deberían repetirse.

## Conceptos clave

### Constantes para reglas del negocio

`const CALIFICACION_MINIMA: f64 = 70.0;` y `const CALIFICACION_EXCELENTE: f64 = 90.0;` viven en un solo lugar: si cambia la política, se edita una línea y no varios `if`.

### Arrays de tamaño fijo

`let calificaciones: [f64; 5] = [95.0, 82.7, 72.0, 78.5, 98.0];` — el tipo `[f64; 5]` indica cinco decimales, y esa longitud es parte del tipo que las funciones también declaran.

### Acumuladores con `for`

```rust
let mut suma = 0.0;
for calificacion in calificaciones {
    suma += calificacion;
}
```

El patrón clásico de reducción: una variable mutable arranca en cero y el ciclo la actualiza.

### Funciones con retorno

```rust
fn calcular_promedio(calificaciones: [f64; 5]) -> f64 {
    // ...
    suma / 5.0
}
```

La última expresión, sin `;`, es el resultado. El promedio se calcula dividiendo entre `5.0` (literal flotante).

### Condicionales encadenados

```rust
let mensaje = if promedio >= CALIFICACION_EXCELENTE {
    "Desempeño sobresaliente"
} else if promedio >= 80.0 {
    "Buen desempeño"
} else {
    // ...
};
```

El `if` completo es una expresión: cada rama devuelve un `&str` y el resultado se guarda en `mensaje`.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Declara `name = "ejemplo_practico"`, versión `0.1.0` y edición `2021`; paquete binario sin dependencias.

### `src/main.rs`

Las constantes ya vistas (`CALIFICACION_MINIMA` y `CALIFICACION_EXCELENTE`) se usan en las funciones y en el comentario final.

**Funciones**

1. `calcular_promedio(calificaciones: [f64; 5]) -> f64`: recorre el array con `for`, acumula en `suma` y divide entre `5.0`. Recibe el array por valor; como `f64` implementa `Copy`, no hay problema en reutilizarlo después.
2. `obtener_estado(promedio: f64) -> &'static str`: compara contra `CALIFICACION_MINIMA` y devuelve `"Aprobado"` o `"No aprobado"`.
3. `contar_aprobadas(notas: [f64; 5]) -> u8`: recorre las notas, cuenta las que son `>= 70.0` y devuelve el total. Aquí se usa `return total;` de forma explícita.

   ```rust
   for nota in notas {
       if nota >= 70.0 {
           total +=1
       }
   }
   return total;
   ```

**`main` paso a paso**

```rust
let nombre = "Lore";
let calificaciones: [f64; 5] = [95.0, 82.7, 72.0, 78.5, 98.0];
```

1. Se calcula `promedio` con la primera función: la suma es `426.2`, dividida entre `5.0` da `85.24`.
2. `obtener_estado(85.24)` devuelve `"Aprobado"`, porque supera `70.0`.
3. Se imprime el encabezado y tres líneas con nombre, promedio y estado.
4. El `if` encadenado elige el comentario: `85.24` no llega a `90.0`, pero sí a `80.0`, así que imprime `"Buen desempeño"`.
5. `contar_aprobadas(calificaciones)` revisa las cinco notas; todas son `>= 70.0`, por lo que devuelve `5`.

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace**:

```bash
cargo run -p ejemplo_practico
```

Salida esperada:

```text
Resumen académico
Estudiante: Lore
Promedio: 85.24
Estado: Aprobado
Comentario: Buen desempeño
Numero de calificaciones aprobadas: 5
```

Para revisar sin ejecutar:

```bash
cargo check -p ejemplo_practico
```

El bloque de comentarios final propone cambiar el nombre y las notas, y experimentar con las constantes y la función `contar_aprobadas`.

## Errores comunes y puntos a tener en cuenta

- **Dividir entre `5` en lugar de `5.0`**: con `f64` el compilador lo acepta, pero sé explícito para no confundir tipos en otros contextos.
- **Cambiar el array a cuatro elementos**: la firma exige `[f64; 5]`; tendrías que ajustar el tipo y el divisor.
- **Duplicar el umbral `70.0`**: usa `CALIFICACION_MINIMA` para que la regla viva en un solo sitio.
- **Comparar con `=` en vez de `>=`**: una nota exactamente igual al mínimo debe aprobar; por eso se usa `>=`.
- **Esperar un promedio redondeado**: Rust imprime `85.24` tal cual; para dos decimales haría falta formatear, por ejemplo con `{:.2}`.
- **Olvidar que `return` lleva `;`**: `return total;` es una sentencia; sin el punto y coma no compila.
