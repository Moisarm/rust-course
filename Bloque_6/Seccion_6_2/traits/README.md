# Sección 6.2 — Traits: comportamiento compartido

## ¿De qué trata este paquete?

Un trait es como un contrato: dice "quien lo implemente debe saber hacer
esto". Si un `Curso` y un `Mentor` saben describirse, podemos tratarlos igual
para imprimir su descripción, aunque sean tipos distintos.

Es la base del polimorfismo en Rust. No hace falta herencia: cada tipo decide
cómo cumple el contrato y el código que lo usa solo pide "algo `Describible`".

## Conceptos clave

**1. Declaración de un trait.** Define métodos sin cuerpo (o con cuerpo por
defecto). Es la firma del comportamiento esperado:

`trait Describible { fn describir(&self) -> String; }`

**2. Implementación para un tipo.** Con `impl Trait for Tipo` rellenas los
métodos. Cada tipo puede dar su propia versión:

`impl Describible for Curso { ... }`

**3. `impl Trait` en argumentos.** `&impl Describible` acepta cualquier tipo
que cumpla el trait, sin nombrar el tipo concreto.

```rust
fn imprimir_descripcion(item: &impl Describible) {
    println!("{}", item.describir());
}
```

**4. Métodos con `&self`.** El trait recibe una referencia para leer el valor
sin tomar ownership; el original sigue disponible después de la llamada.

**5. Trait vs. tipo concreto.** El trait describe capacidades; el `struct`
describe datos. Separarlos permite añadir tipos nuevos sin tocar la función.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara el paquete `traits`, edición 2021, sin dependencias.
Todo el contenido está en `src/main.rs`.

Se define el trait con un único método obligatorio que devuelve un `String`:

```rust
trait Describible {
    fn describir(&self) -> String;
}
```

Luego aparecen `Curso` (nombre y duración) y `Mentor` (nombre y especialidad).
No comparten campos ni jerarquía; lo único que comparten es el trait. Cada uno
lo implementa con `format!`, que crea un texto nuevo sin imprimir todavía:

```rust
impl Describible for Curso {
    fn describir(&self) -> String {
        format!("Curso: {}. Duración: {} horas.", self.nombre, self.duracion_horas)
    }
}
```

`Mentor` hace lo mismo usando `self.especialidad`. `imprimir_descripcion` es
la pieza que generaliza: recibe una referencia a cualquier `Describible` y
llama al método.

```rust
fn imprimir_descripcion(item: &impl Describible) {
    println!("{}", item.describir());
}
```

En `main` se construyen las dos instancias y se pasan a la misma función. Ahí
se ve el valor del trait: una sola firma, dos tipos.

```rust
let curso = Curso {
    nombre: String::from("Rust desde cero"),
    duracion_horas: 24,
};

imprimir_descripcion(&curso);
imprimir_descripcion(&mentor);
```

## Cómo ejecutarlo paso a paso

1. Sitúate en la raíz del workspace `CursoRust`.
2. Ejecuta el paquete por su nombre:

```bash
cargo run -p traits
```

Salida esperada:

```text
Curso: Rust desde cero. Duración: 24 horas.
Mentor: Ana. Especialidad: programación de sistemas.
```

3. Para comprobar solo la compilación: `cargo check -p traits`.

## Errores comunes y puntos a tener en cuenta

- **Olvidar implementar el trait.** Si pasas un tipo sin `impl Describible`,
  el error dirá que el trait no está satisfecho.
- **Confundir `impl Trait` con un tipo dinámico.** `&impl Describible` es
  genérico resuelto al compilar; `&dyn Describible` usa despacho dinámico.
- **Firmas que no coinciden.** El método del `impl` debe tener exactamente la
  misma firma que el trait.
- **`&self` no es opcional por capricho.** Sin la referencia, el método
  consumiría el valor y no podrías reutilizarlo después.
- **Los traits no guardan datos.** Los campos viven en los `struct`; el trait
  solo declara comportamiento.
- **Aprovecha los métodos por defecto.** Si varios tipos comparten la misma
  lógica, dale cuerpo al método en el trait.
