# Sección 4.2 — Reglas de ownership

## ¿De qué trata este paquete?

**Ownership** (propiedad) es el sistema con el que Rust controla la memoria sin recolector de basura. La idea es sencilla: cada valor tiene un único dueño, y cuando ese dueño desaparece, el valor se libera automáticamente. Eso evita fugas de memoria y también el uso de datos ya liberados.

El ejemplo crea un par de `struct` con `String` y les implementa `Drop` para que puedas **ver** el momento exacto en que Rust libera cada recurso. Además muestra qué pasa cuando un valor se mueve a un bloque, a otra variable o a una función.

## Conceptos clave

- **Cada valor tiene un owner**: la variable que lo crea es su dueña.
  ```rust
  let nombre = String::from("Rust"); // `nombre` es la dueña
  ```
- **Solo puede haber un owner a la vez**: al asignar o pasar el valor, la propiedad se transfiere y el anterior deja de ser válido.
  ```rust
  let a = String::from("hola");
  let b = a; // `a` ya no se puede usar; el dueño ahora es `b`
  ```
- **El valor se libera cuando el owner sale de scope**: Rust inserta la llamada a `drop` al final del bloque, sin intervención tuya.
- **`Drop` personalizado**: implementar el trait `Drop` permite ejecutar código justo antes de liberar el valor (útil para cerrar archivos, conexiones, etc.).
  ```rust
  impl Drop for Recurso {
      fn drop(&mut self) { println!("Liberando {}", self.nombre); }
  }
  ```
- **Scopes anidados**: un bloque `{ ... }` crea un ámbito; sus variables mueren al cerrar la llave, antes de continuar con el resto de la función.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` define el binario `reglas_ownership` (edición 2021) y `src/main.rs` concentra todo. Se declaran dos structs muy parecidos, `Recurso` y `Documento`, cada uno con un campo `String`, y se implementa `Drop` para ambos:

```rust
impl Drop for Recurso {
    fn drop(&mut self) {
        println!("Liberando recurso: {}", self.nombre);
    }
}
```

Las funciones `usar_recurso` y `usar_documento` reciben el valor **por valor**, así que toman ownership:

```rust
fn usar_recurso(recurso: Recurso) {
    println!("Usando recurso: {}", recurso.nombre);
}
```

En `main` ocurre la secuencia didáctica:

1. Se crea `externo` con nombre `archivo_configuracion`.
2. Dentro de un bloque interno se crea `temporal`; al cerrar el bloque se imprime `Liberando recurso: conexion_temporal`, lo que demuestra la muerte por scope.
3. `usar_recurso(externo)` mueve `externo`. Al terminar la función se libera: `Liberando recurso: archivo_configuracion`.
4. `nuevo_owner` se asigna a `owner_final`; es un **move** de variable a variable. Solo `owner_final` se puede imprimir (`Owner final: cache_local`).
5. Se crea un `Documento` dentro de un bloque y se imprime su título; al cerrar el bloque se libera. La línea `//let new_owner = documento_temporal;` está comentada justamente porque mover el valor impediría el `println!` posterior.
6. `nuevo_documento` se pasa a `usar_documento`, que lo consume; la línea 90 también está comentada porque después del move el valor ya no es accesible.
7. Al final de `main` cae `owner_final`, por eso el último mensaje es `Liberando recurso: cache_local`.

El orden de las salidas de `Drop` no es magia: es el resultado del scope y de los movimientos.

## Cómo ejecutarlo paso a paso

1. Sitúate en la **raíz del workspace** (`CursoRust/`).
2. Ejecuta el paquete por el nombre declarado en `Cargo.toml`:

   ```bash
   cargo run -p reglas_ownership
   ```

3. Salida esperada:

   ```text
   Recurso externo creado: archivo_configuracion
   Recurso temporal creado: conexion_temporal
   Liberando recurso: conexion_temporal
   Usando recurso: archivo_configuracion
   Liberando recurso: archivo_configuracion
   Owner final: cache_local
   Niggas
   Liberando recursos de Documento: Niggas
   Usando documento: Nuevo Documento
   Liberando recursos de Documento: Nuevo Documento
   Liberando recurso: cache_local
   ```

4. Para comprobar sin ejecutar: `cargo check -p reglas_ownership`.

## Errores comunes y puntos a tener en cuenta

- **Usar una variable después de moverla**: `usar_recurso(externo); println!("{}", externo.nombre);` no compila; el dueño ya es la función.
- **Suponer que asignar copia siempre**: con `String` y structs sin `Copy`, `let b = a;` mueve, no duplica.
- **Intentar devolver el valor sin retorno**: si una función toma ownership y no lo regresa, el valor se libera dentro de ella.
- **Implementar `Drop` y esperar `Copy`**: un tipo con `Drop` no puede implementar `Copy`, porque copiarlo implicaría dos liberaciones.
- **Olvidar el orden LIFO**: al final del scope se libera primero lo declarado último; por eso `cache_local` sale al final.
- **Llamar a `drop` manualmente sobre un campo prestado**: deja el valor parcialmente movido y el compilador lo rechazará; deja que el scope haga su trabajo.
