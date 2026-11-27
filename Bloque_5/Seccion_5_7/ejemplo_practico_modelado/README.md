# Sección 5.7 — Ejemplo práctico: modelar un flujo con structs, enums y `Option`

## ¿De qué trata este paquete?

Este es el cierre del bloque: un pequeño sistema de solicitudes donde cada pieza vista antes tiene
un papel. El `struct Solicitud` reúne los datos, el enum `EstadoSolicitud` representa las etapas
posibles y `Option<String>` modela un aprobador que puede no estar asignado todavía.

La idea es ver cómo se combinan los tipos para que los estados inválidos sean difíciles de
representar: una solicitud aprobada siempre trae su comentario, una rechazada siempre trae su
motivo y "sin aprobador" se expresa con `None`, no con un texto vacío.

## Conceptos clave

- **Struct como agregado.** Agrupa datos que describen una misma entidad.
  ```rust
  struct Usuario { nombre: String, edad: u8 }
  ```
- **Enum para estados excluyentes.** Solo uno puede estar activo a la vez, y cada variante puede
  llevar datos propios, como `Estado::Publicado(String)`.
- **`Option` para lo que puede faltar.** Un campo `Option<String>` dice explícitamente que el valor
  es opcional; quien lo lea debe considerar `Some` y `None`.
- **La combinación modela reglas de negocio.** El tipo del campo `estado` obliga a que una
  `Aprobada` incluya un comentario; no existe una "aprobada sin comentario".
- **`match` sobre referencias.** Para inspeccionar sin mover, se usan `match &solicitud.estado` y
  `match &solicitud.aprobador`; las variables extraídas quedan como préstamos.

## ¿Cómo funciona el código de este paquete?

El `Cargo.toml` declara `ejemplo_practico_modelado`, versión `0.1.0`, edición `2021`, sin
dependencias. Todo el código está en `src/main.rs`. Se definen dos tipos complementarios:

```rust
struct Solicitud {
    id: u32,
    solicitante: String,
    aprobador: Option<String>,
    estado: EstadoSolicitud,
}

enum EstadoSolicitud {
    EnRevision,
    Aprobada(String),
    Rechazada(String),
}
```

`Solicitud` contiene un campo del tipo `EstadoSolicitud` y otro de tipo `Option<String>`. La función
`describir_solicitud` recibe `&Solicitud` y hace dos `match` consecutivos. El primero resuelve el
aprobador opcional:

```rust
match &solicitud.aprobador {
    Some(nombre) => println!("Aprobador asignado: {nombre}"),
    None => println!("Aún no hay aprobador asignado."),
}
```

El segundo interpreta el estado y extrae el dato de cada variante:

```rust
match &solicitud.estado {
    EstadoSolicitud::EnRevision => {
        println!("Estado actual: en revisión.");
    }
    EstadoSolicitud::Aprobada(comentario) => {
        println!("Estado actual: aprobada.");
        println!("Comentario: {comentario}");
    }
    EstadoSolicitud::Rechazada(motivo) => {
        println!("Estado actual: rechazada.");
        println!("Motivo: {motivo}");
    }
}
```

En `main` se crean dos escenarios. El primero está aprobado y tiene aprobador; el segundo sigue en
revisión y no tiene aprobador:

```rust
let solicitud_1 = Solicitud {
    id: 101,
    solicitante: String::from("Maeva"),
    aprobador: Some(String::from("Laura")),
    estado: EstadoSolicitud::Aprobada(String::from("Cumple todos los requisitos.")),
};
```

Finalmente se llama `describir_solicitud` para cada una, separadas por una línea de guiones. Al
compilar puede aparecer la advertencia `variant Rechazada is never constructed`, porque el ejemplo
no crea ninguna solicitud rechazada; es esperada y el ejercicio final invita a usarla.

## Cómo ejecutarlo paso a paso

1. Abre una terminal en la raíz del workspace `CursoRust`.
2. Ejecuta:
   ```bash
   cargo run -p ejemplo_practico_modelado
   ```
3. Salida esperada (puede incluir antes el aviso de `Rechazada`):
   ```text
   Solicitud #101
   Solicitante: Maeva
   Aprobador asignado: Laura
   Estado actual: aprobada.
   Comentario: Cumple todos los requisitos.
   Solicitud #102
   Solicitante: Luis
   Aún no hay aprobador asignado.
   Estado actual: en revisión.
   ```
4. Para comprobar solo la compilación: `cargo check -p ejemplo_practico_modelado`.

El ejercicio propone añadir una tercera solicitud rechazada, implementar
`esta_finalizada(&Solicitud) -> bool` y explicar cómo structs y enums se complementan.

## Errores comunes y puntos a tener en cuenta

- **Intentar imprimir el struct completo.** `Solicitud` no implementa `Display`; imprime los campos
  o deriva `Debug` y usa `{:?}`.
- **Confundir "sin aprobador" con cadena vacía.** Usa `None`; `Some("")` seguiría siendo un
  aprobador asignado sin nombre.
- **Olvidar una variante en el `match` del estado.** Al añadir estados nuevos, el compilador exige
  actualizar `describir_solicitud`; es una ventaja, no un estorbo.
- **Mover la solicitud al describirla.** La función recibe `&Solicitud`; si la pasaras por valor,
  no podrías reutilizarla después.
- **Poner datos del estado en campos separados.** Eso permitiría combinaciones incoherentes (por
  ejemplo, estado `Aprobada` sin comentario); mantenerlos en la variante evita el problema.
- **Ignorar la advertencia de código muerto.** No impide ejecutar, pero recuerda que `Rechazada`
  aún no se usa; el ejercicio final está pensado para cubrirla.
