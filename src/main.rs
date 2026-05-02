use std::io; 
use std::cmp::Ordering; // CORRECTO: Para comparar números
use rand::Rng; 

fn main() {
    println!("¡Vamos a adivinar un número (Está entre 1 a 100)!");
    let numero_aleatorio = rand::thread_rng().gen_range(1..=100);

    loop{
    println!("Introduzca un número: ");

    let mut adivina = String::new();

    io::stdin().read_line(&mut adivina)
        .expect("Error al leer la línea");

        println!("El número introducido es: {adivina}");

        // --- EL TRUCO ESTÁ AQUÍ ---
        // Convertimos el String "adivina" a un número u32
        let adivina: u32 = match adivina.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Por favor, introduce un número válido.");
                continue; // Volvemos al inicio del bucle para pedir otro número
            }
        };

        // Ahora sí: u32 comparado con u32
        match adivina.cmp(&numero_aleatorio) {
            Ordering::Less => println!("¡Demasiado pequeño!"),
            Ordering::Greater => println!("¡Demasiado grande!"),
            Ordering::Equal => {
                println!("¡Ganaste!");
                break;
            }
        }
    }
}