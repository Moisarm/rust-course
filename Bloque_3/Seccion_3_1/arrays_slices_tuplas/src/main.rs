/*
Sección 3.1 - Arrays, slices y tuplas en la práctica

Descripción:
Este programa compara arrays, slices y tuplas usando datos de calificaciones.
También muestra cuándo conviene usar cada estructura y cómo acceder a sus valores.

Diagrama conceptual:
Array  -> colección de tamaño fijo con elementos del mismo tipo
Slice  -> vista prestada de una parte continua de una colección
Tupla  -> agrupación de valores que pueden tener tipos diferentes

Instrucciones:
Ejecuta este paquete desde la raíz CursoRust con:
cargo run -p arrays_slices_tuplas
*/

//nota: un slice sólo muestra elementos de otros conjuntos, no los copia
//
fn mostrar_slice(nombre: &str, valores: &[i32]) {
    //{valores:?} es un formato de depuración, se suele usar en arrays o slices
    println!("{nombre}: {valores:?}");
    //valores.len() muestra la cantidad de elementos del slice
    println!("Cantidad de elementos: {}", valores.len());
}

fn main() {
    let calificaciones: [i32; 5] = [95, 88, 76, 100, 84];

    //0..3 es un rango semi-abierto a diferencia de 0...=3 este no incluye el final
    let primeras_tres = &calificaciones[0..3];
    let ultimas_dos = &calificaciones[3..5];

    mostrar_slice("Primeras tres calificaciones", primeras_tres);
    mostrar_slice("Últimas dos calificaciones", ultimas_dos);

    let perfil_estudiante: (&str, u8, bool) = ("Ana", 20, true);
    //desestructura
    let (nombre, edad, curso_activo) = perfil_estudiante;

    println!("Nombre: {nombre}");
    println!("Edad: {edad}");
    println!("¿Curso activo?: {curso_activo}");
    //los elementos de una tupla se pueden acceder con el nombre de la tupla.indice de la posición del elemento
    println!("Nombre accedido desde la tupla: {}", perfil_estudiante.0);

    let meses = ["enero", "febrero", "marzo"];
    println!("Primer mes registrado: {}", meses[0]);

    let temperaturas:[i32;7] = [20, 18, 25, 17, 22, 30, 8];

    let primeras_tres:&[i32] = &temperaturas[0..3];
    let ultimas_cuatro:&[i32] = &temperaturas[3..7];

   // println!()
    let perfil_ciudad = ("Berlin", temperaturas.len(), true);  

    let (nombre,  total_de_temperaturas, valido) = perfil_ciudad;
    println!("nombre: {nombre}");
    println!("Total de mediciones: {total_de_temperaturas}");
    mostrar_slice("Primeras tres mediciones", primeras_tres);
    mostrar_slice("Ultimas cuatro mediciones", ultimas_cuatro);
    println!("validez: {valido}");
}

/*
Ejercicio autónomo:
1. Crea un array llamado temperaturas con siete valores i32.
2. Crea un slice con las primeras tres temperaturas.
3. Crea otro slice con las últimas cuatro temperaturas.
4. Crea una tupla con el nombre de una ciudad, el número de mediciones y si los datos son válidos.
5. Desestructura la tupla e imprime sus valores.
6. Usa la función mostrar_slice para imprimir ambos slices.
*/