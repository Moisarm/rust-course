# Sección 6.6 — Iteradores

## ¿De qué trata este paquete?

Un iterador recorre una colección elemento a elemento. En lugar de escribir un
bucle con índices, encadenas operaciones: "quédate con los pares, elévalos al
cuadrado y guarda el resultado". Se lee casi como una frase.

La idea clave es que son **lazy** (perezosos): nada se ejecuta hasta que algo
los consume, como `collect()`, `sum()` o un `for`. Eso permite encadenar pasos
sin recorrer la colección varias veces.

## Conceptos clave

**1. `iter()`: préstamo.** Recorre elementos por referencia (`&T`) sin consumir
la colección; puedes seguir usándola después.

**2. `iter_mut()`: préstamo mutable.** Entrega `&mut T`, ideal para modificar
cada elemento en el sitio:

```rust
for punto in puntos.iter_mut() {
    *punto += 5;
}
```

**3. `into_iter()`: consumo.** Toma ownership y entrega los elementos por valor
(`T`). Después ya no puedes usar la colección original.

**4. Adaptadores vs. consumidores.** `filter` y `map` son adaptadores: no hacen
nada solos. `collect` y `sum` son consumidores: disparan el trabajo.

**5. Laziness.** La cadena se evalúa de una vez al consumirse; cada elemento
pasa por los adaptadores de forma perezosa, no en pasadas separadas.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `iterators`, edición 2021, sin dependencias.
Todo el ejemplo está en `src/main.rs`.

Se parte de un vector de enteros. La primera cadena filtra los pares y los
eleva al cuadrado. Nota el `*numero` en `filter`: el iterador entrega
referencias, así que hay que desreferenciar para operar con el `i32`:

```rust
let numeros = vec![1, 2, 3, 4, 5, 6];

let pares_al_cuadrado: Vec<i32> = numeros
    .iter()
    .filter(|numero| *numero % 2 == 0)
    .map(|numero| numero * numero)
    .collect();

println!("Pares al cuadrado: {pares_al_cuadrado:?}");
```

En `map`, `numero` ya es `&i32` y la multiplicación funciona sin desreferenciar
porque `&i32 * &i32` está implementado. El resultado se anota como `Vec<i32>`
para que `collect` sepa qué construir.

Después se consume el mismo vector con `sum`. Como `iter()` solo presta, el
vector sigue disponible:

```rust
let suma_total: i32 = numeros.iter().sum();
println!("Suma total: {suma_total}");
```

El tercer bloque usa `iter_mut` para modificar los elementos en el lugar. El
`*punto += 5` es obligatorio porque `punto` es `&mut i32`:

```rust
let mut puntos = vec![10, 20, 30];

for punto in puntos.iter_mut() {
    *punto += 5;
}

println!("Puntos actualizados: {puntos:?}");
```

Por último, `into_iter` consume el vector de `String`. Cada `nombre` es un
`String` propio, no una referencia, y el vector queda inutilizable después:

```rust
let nombres = vec![String::from("Ana"), String::from("Luis")];

for nombre in nombres.into_iter() {
    println!("Nombre consumido: {nombre}");
}
```

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p iterators
```

Salida esperada:

```text
Pares al cuadrado: [4, 16, 36]
Suma total: 21
Puntos actualizados: [15, 25, 35]
Nombre consumido: Ana
Nombre consumido: Luis
```

3. Verifica la compilación sin ejecutar: `cargo check -p iterators`.

## Errores comunes y puntos a tener en cuenta

- **Olvidar consumir la cadena.** Un `map` o `filter` sin `collect`, `sum` o
  `for` no produce nada y el compilador avisa de un valor sin usar.
- **Usar el vector después de `into_iter()`.** El ownership se movió. Si aún
  lo necesitas, usa `iter()`.
- **Confundir `&i32` con `i32`.** En `filter` suele hacer falta `*numero`;
  revisa qué tipo entrega cada adaptador.
- **`collect` necesita saber el destino.** Anota `let resultado: Vec<_>` o usa
  turbofish; si no, no puede inferir el tipo.
- **Mutar sin `mut`.** `iter_mut()` requiere que el vector sea `let mut`.
- **No todo adaptador es gratis.** `collect` intermedio crea un vector nuevo;
  a veces conviene una sola cadena.
