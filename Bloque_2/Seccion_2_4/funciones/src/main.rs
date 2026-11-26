/*
Sección 2.4 - Funciones

Descripción:
Este programa muestra cómo declarar funciones en Rust, cómo usar parámetros,
cómo regresar valores y cómo trabajar con expresiones implícitas.

Diagrama conceptual:
fn nombre_funcion(parametro: Tipo) -> TipoRetorno {
    expresión_final
}

Puntos clave:
- fn declara una función.
- Cada parámetro necesita tipo explícito.
- El tipo de retorno se escribe después de ->.
- La última expresión sin punto y coma puede ser el valor de retorno.

Instrucciones:
Ejecuta este paquete desde la raíz CursoRust con:
cargo run -p funciones
*/

fn saludar(nombre: &str) {
    println!("Hola, {nombre}. Bienvenida al bloque de funciones.");
}

fn calcular_area_rectangulo(base: u32, altura: u32) -> u32 {
    base * altura
}

fn convertir_celsius_a_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0 / 5.0) + 32.0
}

fn evaluar_aprobacion(promedio: f64) -> &'static str {
    if promedio >= 70.0 {
        "Aprobado"
    } else {
        "No aprobado"
    }
}

fn calcular_doble(numero:i32)->i32{
    numero * 2
}

fn calcular_promedio(valor:f64, valor2:f64, valor3:f64) -> f64{
    (valor + valor2 + valor3)/3.0
}

fn obtener_estado(estado:f64) -> &'static str{
    if estado <= 25.0{
        "Necesita mejorar"
    } else if estado <= 70.0 {
        "Regular"
    } else{
        "Excelente"
    }
}
fn main() {
    saludar("Lore");

    let area = calcular_area_rectangulo(8, 5);
    println!("Área del rectángulo: {area}");

    let temperatura_f = convertir_celsius_a_fahrenheit(25.0);
    println!("25 grados Celsius equivalen a {temperatura_f} grados Fahrenheit");

    let resultado = evaluar_aprobacion(86.5);
    println!("Resultado del estudiante: {resultado}");

    let numero = 132;
    let doble = calcular_doble(numero);
    println!("El doble de {numero} es {doble}");

    let promedio = calcular_promedio(50.0, 55.5, 80.3);
    println!("El promedio es {promedio}");

    let estado = obtener_estado(50.5);
    println!("El estado es {estado}");
}

/*
Ejercicio autónomo:
1. Crea una función llamada calcular_doble que reciba un i32 y regrese el doble.
2. Crea una función llamada calcular_promedio que reciba tres calificaciones f64 y regrese su promedio.
3. Crea una función llamada obtener_estado que reciba un promedio f64 y regrese "Excelente", "Regular" o "Necesita mejorar".
4. Llama las tres funciones desde main.
5. Imprime los resultados de forma clara.
*/