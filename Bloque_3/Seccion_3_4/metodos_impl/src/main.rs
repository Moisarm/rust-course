/*
Sección 3.4 - Métodos e implementación con impl

Descripción:
Este programa muestra cómo definir métodos dentro de un bloque impl.
Se usan métodos con self, &self y &mut self, además de una función asociada.

Diagrama conceptual:
impl Tipo {
    fn nueva(...) -> Self      -> función asociada, no recibe self
    fn leer(&self) -> ...      -> método que lee la instancia
    fn cambiar(&mut self)      -> método que modifica la instancia
    fn consumir(self) -> ...   -> método que toma ownership de la instancia
}

Instrucciones:
Ejecuta este paquete desde la raíz CursoRust con:
cargo run -p metodos_impl
*/

struct Cuenta {
    titular: String,
    saldo: f64,
}

struct Curso{
    nombre:String,
    estudiantes_inscritos:u32,
    cupo_maximo:u32
}
impl Curso {
    fn new(nombre:String, cupo_maximo:u32) -> Self{
        Self{
            nombre,
            estudiantes_inscritos:0,
            cupo_maximo:cupo_maximo
        }
    }

    fn hay_cupo(&self) -> bool{
        if self.estudiantes_inscritos >= self.cupo_maximo{
            return false
        }

        true
    }

    fn inscribir_estudiante(&mut self) {
        let esta_habilitado = self.hay_cupo();

        if !esta_habilitado{
            println!("No es posible inscribir estudiantes en este curso, inscritos: {}, cupo maximo {}", self.estudiantes_inscritos, self.cupo_maximo);
            return
        }

        self.estudiantes_inscritos += 1
    }

    fn close(self) -> String{
        format!("Curso '{}' cerrado", self.nombre)
    }

}

impl Cuenta {
    fn nueva(titular: &str, saldo_inicial: f64) -> Self {
        Self {
            titular: String::from(titular),
            saldo: saldo_inicial,
        }
    }

    fn resumen(&self) -> String {
        format!("{} tiene un saldo de ${:.2}", self.titular, self.saldo)
    }

    fn depositar(&mut self, cantidad: f64) {
        self.saldo += cantidad;
    }

    //Acá al pasarle el self le das el ownership de esa variable por lo cual la variable curso deja de existir
    fn cerrar(self) -> String {
        format!("Cuenta de {} cerrada con ${:.2}", self.titular, self.saldo)
    }
}

fn main() {
    let mut cuenta = Cuenta::nueva("Ana", 1500.0);

    println!("{}", cuenta.resumen());

    cuenta.depositar(500.0);
    println!("{}", cuenta.resumen());

    let mensaje_cierre = cuenta.cerrar();
    println!("{mensaje_cierre}");

    let mut curso:Curso = Curso::new(String::from("Rust Course"), 10);

    println!("Curso: {}, Inscritos: {}", curso.nombre, curso.estudiantes_inscritos );

    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();
    curso.inscribir_estudiante();

    println!("Curso: {}, Inscritos: {}", curso.nombre, curso.estudiantes_inscritos );
    println!("{}", curso.close());
    
}





/*
Ejercicio autónomo:
1. Crea un struct llamado Curso con nombre, estudiantes_inscritos y cupo_maximo.
2. Implementa una función asociada nueva para crear un Curso.
3. Implementa un método hay_cupo que use &self y regrese bool.
4. Implementa un método inscribir_estudiante que use &mut self y aumente estudiantes_inscritos solo si hay cupo.
5. Desde main, crea un curso, intenta inscribir estudiantes e imprime el resultado.
*/