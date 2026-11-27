# Sección 2.5 — Control de flujo

## ¿De qué trata este paquete?

Un programa necesita tomar decisiones y repetir tareas. Rust cubre eso con `if`, `else if` y `else` para elegir caminos, y con `loop`, `while` y `for` para repetir bloques de código.

Este paquete muestra los seis mecanismos en acción, con ejemplos cortos y una segunda tanda que refuerza los mismos conceptos. Un detalle importante: en Rust los `if` y los `loop` pueden **devolver un valor**, así que se pueden asignar a una variable.

## Conceptos clave

### `if` / `else if` / `else`

```rust
if calificacion >= 90 {
    println!("Nivel: excelente");
} else if calificacion >= 70 {
    println!("Nivel: aprobado");
} else {
    println!("Nivel: no aprobado");
}
```

Las condiciones deben ser `bool`; Rust no acepta números como “verdadero”. Se evalúan en orden y se ejecuta la primera rama que coincida.

### `if` como expresión

```rust
let tiene_beca = if calificacion >= 85 { true } else { false };
```

Ambas ramas devuelven el mismo tipo, así que el `if` completo produce un valor asignable.

### `loop` con `break` que devuelve valor

```rust
let resultado = loop {
    contador += 1;
    if contador == 5 {
        break contador * 10;
    }
};
```

`loop` repite hasta que un `break` lo detiene. Ese `break` puede llevar una expresión que se convierte en el valor del ciclo.

### `while`

```rust
while cuenta_regresiva > 0 {
    println!("Cuenta regresiva: {cuenta_regresiva}");
    cuenta_regresiva -= 1;
}
```

Repite mientras la condición sea `true`. Si nunca cambia, el ciclo no termina nunca.

### `for` sobre arrays y rangos

`for numero in numeros` recorre la colección y `for numero in 1..=3` recorre un rango. `for` evita el índice manual; `1..=3` es **inclusivo** (incluye el 3), mientras que `1..3` lo excluiría.

## ¿Cómo funciona el código de este paquete?

### `Cargo.toml`

Declara `name = "control_flujo"`, versión `0.1.0` y edición `2021`; paquete binario sin dependencias.

### `src/main.rs`

El `main` está dividido en dos mitades que repiten los mismos patrones con otros datos.

1. `calificacion = 86` entra en la segunda rama, así que imprime `"Nivel: aprobado"`.
2. `tiene_beca` se calcula con un `if` expresivo: `86 >= 85` da `true`.
3. `contador` empieza en `0` y crece dentro de un `loop`. Cuando llega a `5`, `break contador * 10` devuelve `50` y termina el ciclo.
4. `while cuenta_regresiva > 0` imprime `3`, `2`, `1`; al llegar a `0` la condición falla.
5. `for numero in numeros` recorre el array `[10, 20, 30, 40]`.
6. `for numero in 1..=3` imprime `1`, `2`, `3`.
7. Con `puntos = 50` el `if / else if / else` cae en `"Nivel: medio"` (`50 <= 70`).
8. Se vuelve a declarar `contador` con `let mut contador: u8 = 0;` (shadowing). El `loop` se detiene en `4` y devuelve `contador * 2`, es decir `8`.
9. `while cuenta != 0` hace otra cuenta regresiva desde `5` hasta `1`.
10. `for nombre in nombres` recorre el array de textos e imprime `Moises`, `Lore` y `Susy`.

## Cómo ejecutarlo paso a paso

Desde la **raíz del workspace**:

```bash
cargo run -p control_flujo
```

Salida esperada (resumida):

```text
Nivel: aprobado
¿Tiene beca?: true
Resultado del loop: 50
Cuenta regresiva: 3
Cuenta regresiva: 2
Cuenta regresiva: 1
Inicio del recorrido con for:
Número del array: 10
Número del array: 20
Número del array: 30
Número del array: 40
Rango del 1 al 3:
Número del rango: 1
Número del rango: 2
Número del rango: 3
Nivel: medio
Resultado Loop: 8
Cuenta regresiva: 5
... (4, 3, 2, 1)
Moises
Lore
Susy
```

Para revisar sin ejecutar:

```bash
cargo check -p control_flujo
```

## Errores comunes y puntos a tener en cuenta

- **Usar una condición no booleana**: `if 1 { ... }` no compila; escribe `if 1 != 0`.
- **Olvidar actualizar la variable del `while`**: si la condición nunca cambia, el programa se queda colgado.
- **Pensar que `1..3` incluye el 3**: no lo hace; para incluirlo usa `1..=3`.
- **Olvidar el `;` tras `break valor`**: el `break` con valor es una sentencia y necesita punto y coma.
- **Asignar un `loop` sin `break` con valor**: el bloque nunca termina y no produce ningún resultado.
- **Creer que `for` necesita índices**: en Rust lo normal es iterar directamente la colección; si necesitas el índice, usa `.enumerate()`.
