# Sección 6.4 — Traits estándar: `Debug`, `Clone`, `Copy`, `Default` y `PartialEq`

## ¿De qué trata este paquete?

Rust trae un catálogo de traits que casi cualquier tipo acaba necesitando:
imprimirse para depurar, duplicarse, copiarse, crearse vacío o compararse.
Muchos se generan automáticamente con `#[derive(...)]`.

Este paquete muestra esos cinco en dos tipos propios. La diferencia clave está
entre `Clone` (duplicación explícita, puede ser cara) y `Copy` (copia
implícita, solo para datos simples).

## Conceptos clave

**1. `Debug`.** Permite imprimir con `{:?}`; ideal para desarrollo, no para
mensajes de usuario final: `#[derive(Debug)]`.

**2. `Clone`.** Crea una copia profunda cuando llamas a `.clone()`. Funciona
también con tipos que poseen memoria en el heap, como `String`.

**3. `Copy`.** La asignación copia bits y el original sigue usable. Solo se
puede derivar si todos los campos son `Copy`:

```rust
#[derive(Copy, Clone)]
struct Punto { x: i32, y: i32 }
```

**4. `Default`.** Aporta un valor neutro mediante `Default::default()` o
`Tipo::default()`. Los números se inicializan a `0`.

**5. `PartialEq`.** Habilita `==` y `!=`. Compara campo por campo cuando se
deriva: `#[derive(PartialEq)]`.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `traits_estandar`, edición 2021, sin
dependencias. Todo el ejemplo está en `src/main.rs`.

El primer tipo deriva tres traits. No incluye `Copy` porque contiene un
`String`, que no es `Copy`:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Usuario {
    nombre: String,
    activo: bool,
}
```

El segundo solo usa campos `i32`, así que sí puede derivar `Copy` (además de
`Clone`, que es requisito). También deriva `Default` y `PartialEq`:

```rust
#[derive(Debug, Copy, Clone, Default, PartialEq)]
struct Punto {
    x: i32,
    y: i32,
}
```

En `main` se crea `usuario_1` y se clona de forma explícita. Después se
imprimen ambos y se comparan; como los campos son iguales, el resultado es
`true`:

```rust
let usuario_1 = Usuario {
    nombre: String::from("Ana"),
    activo: true,
};

let usuario_2 = usuario_1.clone();

println!("¿Son iguales?: {}", usuario_1 == usuario_2);
```

Con `Punto` ocurre algo distinto: `punto_b = punto_a` no mueve el valor,
porque `Punto` es `Copy`. Luego se crea un punto por defecto, equivalente al
origen `(0, 0)`, y se compara con `punto_a`:

```rust
let punto_a = Punto { x: 3, y: 4 };
let punto_b = punto_a;
let punto_origen = Punto::default();

println!("Punto B copiado: {punto_b:?}");
println!("Punto por defecto: {punto_origen:?}");
println!("¿Punto A es el origen?: {}", punto_a == punto_origen);
```

La comparación final da `false` porque `(3, 4)` no es `(0, 0)`.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete:

```bash
cargo run -p traits_estandar
```

Salida esperada:

```text
Usuario 1: Usuario { nombre: "Ana", activo: true }
Usuario 2 clonado: Usuario { nombre: "Ana", activo: true }
¿Son iguales?: true
Punto A: Punto { x: 3, y: 4 }
Punto B copiado: Punto { x: 3, y: 4 }
Punto por defecto: Punto { x: 0, y: 0 }
¿Punto A es el origen?: false
```

3. Comprueba la compilación sin ejecutar: `cargo check -p traits_estandar`.

## Errores comunes y puntos a tener en cuenta

- **Derivar `Copy` con un `String`.** Es el error más típico: `String` no es
  `Copy`, así que el `derive` falla. Usa solo `Clone` en ese caso.
- **Creer que `.clone()` es gratis.** Duplica datos; en bucles grandes puede
  ser costoso.
- **`Copy` y `Clone` van juntos.** Todo tipo `Copy` debe implementar `Clone`;
  por eso se derivan ambos.
- **`Default` no siempre existe.** Un tipo con campos sin valor neutro tendrá
  que implementarlo a mano.
- **`PartialEq` no implica orden.** Para usar `<` o `>` hace falta `PartialOrd`
  / `Ord`.
- **`Debug` no es `Display`.** `{:?}` funciona gracias a `Debug`; para `{}`
  haría falta implementar `Display` manualmente.
