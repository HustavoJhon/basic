# Errores en Rust

Rust no tiene excepciones. Una operación que puede fallar devuelve un `Result`:

```text
enum Result<T, E> { Ok(T), Err(E) }
```

```rust
fn main() {
    match "36".parse::<u32>() {
        Ok(edad) => println!("{}", edad + 1), // 37
        Err(error) => println!("No válido: {error}"),
    }

    let malo = "abc".parse::<u32>();
    println!("{}", malo.is_err()); // true
    println!("{}", malo.unwrap_or(0)); // 0
}
```

El posible fallo está en el tipo: no se llega al valor sin decidir qué hacer con él.

## El operador ?

Si el resultado es `Ok`, saca el valor; si es `Err`, sale de la función y devuelve el
error a quien llamó.

```rust
use std::num::ParseIntError;

fn sumar(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    Ok(a + b)
}

fn main() {
    println!("{:?}", sumar("2", "3")); // Ok(5)
    println!("{}", sumar("2", "x").is_err()); // true
}
```

Solo se puede usar en funciones que devuelven `Result` u `Option`.

## Un error propio

Un enum con todos los fallos posibles. `From` permite que `?` convierta unos en otros.

```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ErrorEdad {
    NoEsNumero(ParseIntError),
    FueraDeRango(i32),
}

impl fmt::Display for ErrorEdad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoEsNumero(_) => write!(f, "no es un número"),
            Self::FueraDeRango(edad) => write!(f, "{edad} está fuera de rango"),
        }
    }
}

impl std::error::Error for ErrorEdad {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NoEsNumero(error) => Some(error),
            Self::FueraDeRango(_) => None,
        }
    }
}

impl From<ParseIntError> for ErrorEdad {
    fn from(error: ParseIntError) -> Self {
        Self::NoEsNumero(error)
    }
}

fn leer_edad(texto: &str) -> Result<i32, ErrorEdad> {
    let edad: i32 = texto.trim().parse()?; // ParseIntError → ErrorEdad
    if !(0..=130).contains(&edad) {
        return Err(ErrorEdad::FueraDeRango(edad));
    }
    Ok(edad)
}

fn main() {
    for texto in ["36", "abc", "200"] {
        match leer_edad(texto) {
            Ok(edad) => println!("{edad}"), // 36
            Err(error) => println!("Error: {error}"), // Error: no es un número
        }
    }
}
```

En proyectos reales, [`thiserror`](https://docs.rs/thiserror) escribe esa parte
repetitiva y [`anyhow`](https://docs.rs/anyhow) ofrece un error único para aplicaciones.

## Errores en main

`Box<dyn Error>` admite cualquier error. Si `main` devuelve `Err`, el programa lo muestra
y termina con un código distinto de cero.

```rust
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let ruta = std::env::temp_dir().join("notas_rust.txt");
    fs::write(&ruta, "uno\ndos\n")?;

    let contenido = fs::read_to_string(&ruta)?;
    println!("{}", contenido.lines().count()); // 2

    fs::remove_file(&ruta)?;
    Ok(())
}
```

## panic, unwrap y expect

`panic!` detiene el programa. Se reserva para fallos de programación, no para lo que
puede ocurrir en un uso normal, como un archivo que no existe.

- `unwrap()` saca el valor o entra en pánico. Vale para pruebas y borradores.
- `expect("motivo")` hace lo mismo y explica por qué se esperaba que funcionara.

## Probar lo que funciona y lo que falla

`cargo test` ejecuta las funciones marcadas con `#[test]`.

```rust
fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("división entre cero".to_string());
    }
    Ok(a / b)
}

fn main() {
    println!("{:?}", dividir(10, 2)); // Ok(5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divide() {
        assert_eq!(dividir(9, 3), Ok(3));
    }

    #[test]
    fn rechaza_el_cero() {
        assert!(dividir(1, 0).is_err());
    }
}
```

## Practica

1. Escribe `leer_precio(texto) -> Result<f64, String>` que rechace negativos.
2. Suma los números de un archivo, uno por línea, usando `?`.
3. Añade `Vacio` a `ErrorEdad` y una prueba para cada caso.

Sigue con [colecciones](colecciones.md).
