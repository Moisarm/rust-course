# Sección 5.2 — Métodos y funciones asociadas

## ¿De qué trata este paquete?

Los datos por sí solos no hacen nada: necesitan comportamiento. En Rust ese comportamiento se
escribe en un bloque `impl`, donde conviven las **funciones asociadas** (no reciben `self`, se
llaman desde el tipo) y los **métodos** (reciben `self`, `&self` o `&mut self`, se llaman desde una
instancia).

Este paquete usa un `Rectangulo` para mostrar las tres piezas típicas: un constructor
`Rectangulo::nuevo`, un método de lectura `area`/`es_cuadrado` y un método de modificación
`redimensionar`.

## Conceptos clave

- **Bloque `impl`.** Ahí se agrupan las funciones que pertenecen a un tipo. Un mismo tipo puede
  tener varios bloques `impl`.

  ```rust
  impl Rectangulo {
      fn area(&self) -> u32 { self.base * self.altura }
  }
  ```

- **Función asociada.** No tiene `self`; se invoca con `Tipo::funcion(...)`. Suele usarse como
  constructor.

  ```rust
  let r = Rectangulo::nuevo(10, 5);
  ```

- **Método de lectura (`&self`).** Toma prestada la instancia sin moverla ni modificarla.

  ```rust
  println!("{}", r.area());
  ```

- **Método de modificación (`&mut self`).** Necesita una instancia mutable y puede cambiar sus
  campos.

  ```rust
  let mut r = Rectangulo::nuevo(10, 5);
  r.redimensionar(8, 8);
  ```

- **`Self`.** Dentro del `impl`, `Self` es un alias del tipo que se está implementando; evita
  repetir el nombre.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `metodos_funciones_asociadas`, versión `0.1.0`, edición `2021`,
sin dependencias. Todo el código está en `src/main.rs`.

Se define un struct sencillo con dos enteros:

```rust
struct Rectangulo {
    base: u32,
    altura: u32,
}
```

El bloque `impl Rectangulo` contiene cuatro funciones. La primera es la función asociada
constructora; nota el atajo de inicialización de campos, donde `base` y `altura` se toman de los
parámetros con el mismo nombre:

```rust
fn nuevo(base: u32, altura: u32) -> Self {
    Self { base, altura }
}
```

La segunda y la tercera son métodos de lectura. Reciben `&self`, así que solo observan la instancia:

```rust
fn area(&self) -> u32 {
    self.base * self.altura
}

fn es_cuadrado(&self) -> bool {
    self.base == self.altura
}
```

La cuarta es el método de modificación. Recibe `&mut self` y asigna nuevos valores a los campos:

```rust
fn redimensionar(&mut self, nueva_base: u32, nueva_altura: u32) {
    self.base = nueva_base;
    self.altura = nueva_altura;
}
```

En `main`, la instancia se crea con la función asociada y debe ser `mut` porque después se
redimensiona. El flujo es: calcular el área inicial (10 × 5 = 50), comprobar que no es cuadrado,
cambiar a 8 × 8, y volver a calcular área (64) y comprobación (ahora sí es cuadrado).

## Cómo ejecutarlo paso a paso

1. Sitúate en la raíz del workspace `CursoRust`.
2. Ejecuta:
   ```bash
   cargo run -p metodos_funciones_asociadas
   ```
3. Salida esperada:
   ```text
   Área inicial: 50
   ¿Es cuadrado?: false
   Área después de redimensionar: 64
   ¿Es cuadrado ahora?: true
   ```
4. Para verificar la compilación: `cargo check -p metodos_funciones_asociadas`.

El ejercicio final pide crear `CuentaBancaria` con `titular` y `saldo`, una función asociada
`nueva`, un método `saldo_actual(&self)` y un método `depositar(&mut self, ...)`, y explicar la
diferencia entre función asociada y método.

## Errores comunes y puntos a tener en cuenta

- **Llamar un método como función asociada.** `Rectangulo::area()` no compila: `area` necesita una
  instancia (`figura.area()`).
- **Olvidar `mut` en la instancia.** `redimensionar` exige `&mut self`; sin `let mut figura` el
  compilador rechaza la llamada.
- **Confundir `self` con `Self`.** `self` es la instancia; `Self` es el tipo. `Self { ... }`
  construye un valor del tipo actual.
- **Poner `self` en el constructor.** `nuevo` no debe recibir `self`, porque se llama antes de que
  exista la instancia.
- **Creer que `&self` permite modificar.** Con `&self` los campos son de solo lectura; para cambiar
  algo hace falta `&mut self`.
