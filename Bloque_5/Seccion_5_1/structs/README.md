# Sección 5.1 — Structs: agrupar datos con nombre y tipo

## ¿De qué trata este paquete?

Un `struct` es una forma de agrupar varios datos que pertenecen a la misma cosa. En lugar de tener
variables sueltas como `nombre`, `matricula` y `promedio`, puedes crear un solo valor llamado
`Estudiante` que contenga todo eso junto y bien etiquetado.

Este paquete muestra cómo definir un struct, crear instancias, leer sus campos con la sintaxis de
punto y modificar los campos de una instancia mutable. Es la base para modelar cualquier entidad
del mundo real dentro de un programa Rust.

## Conceptos clave

- **Definición vs. instancia.** La definición describe qué campos existen; la instancia les da
  valores concretos.

  ```rust
  struct Punto { x: i32, y: i32 }          // definición
  let p = Punto { x: 1, y: 2 };            // instancia
  ```

- **Campos con nombre y tipo.** Cada campo declara su tipo y se accede a él con `.campo`. Rust
  conoce el tipo exacto en tiempo de compilación.

  ```rust
  println!("{}", p.x);
  ```

- **Mutabilidad a nivel de variable.** No se marca un campo como mutable: se marca la variable.
  Si la instancia no es `mut`, ninguno de sus campos puede cambiar.

  ```rust
  let mut p = Punto { x: 1, y: 2 };
  p.x = 10; // válido porque `p` es mutable
  ```

- **Propiedad de los datos.** Un campo `String` es dueño de su texto; un `u32` o un `f64` se copian
  sin problema porque implementan `Copy`.

- **Los structs no se imprimen solos.** `println!("{}", instancia)` no compila sin implementar
  `Display`; por eso el ejemplo imprime campo por campo.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` es mínimo: el paquete se llama `structs`, versión `0.1.0` y edición `2021`. No hay
dependencias externas ni módulos adicionales; todo vive en `src/main.rs`.

Primero se define el molde con cuatro campos de tipos distintos:

```rust
struct Estudiante {
    nombre: String,
    matricula: u32,
    promedio: f64,
    activo: bool,
}
```

Dentro de `main` se crea la primera instancia como `mut`, porque más adelante se van a cambiar dos
campos. Cada campo recibe un valor del tipo declarado:

```rust
let mut estudiante_1 = Estudiante {
    nombre: String::from("Ana"),
    matricula: 2025001,
    promedio: 9.4,
    activo: true,
};
```

Después se leen los campos con la sintaxis de punto y se imprimen con `println!`:

```rust
println!("Nombre: {}", estudiante_1.nombre);
println!("Matrícula: {}", estudiante_1.matricula);
```

La parte importante llega con las asignaciones. Solo funcionan porque `estudiante_1` es `mut`:

```rust
estudiante_1.promedio = 9.7;
estudiante_1.activo = false;
```

Luego se imprime el estado actualizado y se crea una segunda instancia, `estudiante_2`, que no
necesita ser mutable porque solo se lee su nombre. El programa termina mostrando ese nombre.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust` (donde está el `Cargo.toml` grande).
2. Ejecuta el paquete por su nombre:
   ```bash
   cargo run -p structs
   ```
3. Salida esperada (resumida):
   ```text
   Nombre: Ana
   Matrícula: 2025001
   Promedio inicial: 9.4
   ¿Activo?: true
   Promedio actualizado: 9.7
   ¿Activo después de actualizar?: false
   Segundo estudiante: Luis
   ```
4. Si quieres comprobar que compila sin ejecutar:
   ```bash
   cargo check -p structs
   ```

El bloque de comentarios al final propone un ejercicio: crear un struct `Libro` con `titulo`,
`autor`, `paginas` y `disponible`, imprimirlo, cambiar `disponible` y explicar por qué la variable
debe ser mutable.

## Errores comunes y puntos a tener en cuenta

- **Olvidar `mut`.** Si declaras `let estudiante = ...` y luego intentas `estudiante.promedio = 9.7`,
  el compilador dará `cannot assign to ... as it is not declared as mutable`.
- **Confundir `String` con `&str`.** `nombre: String` espera un `String`; usa
  `String::from("Ana")` o `"Ana".to_string()`, no un literal suelto.
- **Intentar imprimir el struct completo.** `println!("{}", estudiante_1)` falla porque falta
  `Display`. Imprime los campos o deriva `Debug` y usa `{:?}`.
- **Crear la instancia sin todos los campos.** Rust exige inicializar cada campo declarado; no hay
  valores por defecto automáticos.
- **Mover un campo y seguir usando el struct.** Acceder a `estudiante.nombre` por valor mueve el
  `String`; si necesitas conservar el struct, presta el campo con `&` o clónalo.
