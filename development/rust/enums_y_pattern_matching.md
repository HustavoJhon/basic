# Enums y pattern matching en Rust

Un enum es un valor que puede ser **una** de varias opciones. Cada opción puede llevar
sus propios datos.

```rust
enum Figura {
    Circulo { radio: f64 },
    Rectangulo { ancho: f64, alto: f64 },
    Punto,
}

fn area(figura: &Figura) -> f64 {
    match figura {
        Figura::Circulo { radio } => std::f64::consts::PI * radio * radio,
        Figura::Rectangulo { ancho, alto } => ancho * alto,
        Figura::Punto => 0.0,
    }
}

fn main() {
    println!("{:.2}", area(&Figura::Circulo { radio: 1.0 })); // 3.14
    println!("{}", area(&Figura::Rectangulo { ancho: 3.0, alto: 4.0 })); // 12
    println!("{}", area(&Figura::Punto)); // 0
}
```

`match` obliga a cubrir todas las opciones. Si añades una figura, el compilador señala
cada `match` que falta actualizar.

## Patrones

```rust
fn describir(n: i32) -> &'static str {
    match n {
        0 => "cero",
        1 | 2 => "uno o dos",
        3..=9 => "una cifra",
        x if x < 0 => "negativo",
        _ => "grande",
    }
}

fn main() {
    println!("{}", describir(2)); // uno o dos
    println!("{}", describir(-4)); // negativo
    println!("{}", describir(50)); // grande
}
```

Se prueban en orden. `_` recoge lo que quede; con enums propios es mejor evitarlo, para
que el compilador siga avisando.

## Option: puede no haber valor

Rust no tiene `null`. Lo que puede faltar es un `Option<T>`, que es un enum con
`Some(valor)` y `None`.

```rust
fn buscar(nombres: &[&str], buscado: &str) -> Option<usize> {
    nombres.iter().position(|nombre| *nombre == buscado)
}

fn main() {
    let nombres = ["Ada", "Alan"];

    match buscar(&nombres, "Alan") {
        Some(posicion) => println!("Está en {posicion}"),
        None => println!("No está"),
    }

    if let Some(posicion) = buscar(&nombres, "Ada") {
        println!("{posicion}"); // 0
    }

    println!("{}", buscar(&nombres, "Grace").is_none()); // true
}
```

`if let` evita un `match` completo cuando solo importa un caso.

Métodos que ahorran código:

| Método | Hace |
|---|---|
| `unwrap_or(x)` | el valor, o `x` si no hay |
| `map(f)` | transforma el valor si existe |
| `and_then(f)` | encadena otra operación que da un `Option` |
| `ok_or(error)` | lo convierte en `Result` |
| `unwrap()` | el valor, o detiene el programa |

```rust
fn main() {
    let edad: Option<u32> = Some(36);
    println!("{}", edad.map(|e| e + 1).unwrap_or(0)); // 37

    let nada: Option<u32> = None;
    println!("{}", nada.unwrap_or(18)); // 18
}
```

## let else

Extrae el valor o sale de la función. El camino normal queda sin anidar.

```rust
fn dominio(correo: &str) -> &str {
    let Some((_, dominio)) = correo.split_once('@') else {
        return "sin dominio";
    };
    dominio
}

fn main() {
    println!("{}", dominio("ada@ejemplo.com")); // ejemplo.com
    println!("{}", dominio("ada")); // sin dominio
}
```

## Modelar estados

Con un `bool` para «cargando» y otro para «error» caben combinaciones absurdas. Con un
enum, no:

```rust
enum Descarga {
    EnCurso { porcentaje: u8 },
    Lista(Vec<u8>),
    Fallida(String),
}

impl Descarga {
    fn resumen(&self) -> String {
        match self {
            Self::EnCurso { porcentaje } => format!("{porcentaje} %"),
            Self::Lista(datos) => format!("{} bytes", datos.len()),
            Self::Fallida(motivo) => format!("Error: {motivo}"),
        }
    }
}

fn main() {
    let estados = [
        Descarga::EnCurso { porcentaje: 40 },
        Descarga::Lista(vec![1, 2, 3]),
        Descarga::Fallida("sin red".to_string()),
    ];
    for estado in &estados {
        println!("{}", estado.resumen());
    }
}
```

## Practica

1. Crea un enum `Semaforo` con un método `siguiente`.
2. Escribe `dividir(a: i32, b: i32) -> Option<i32>`.
3. Modela las órdenes de una calculadora y evalúalas con `match`.

Sigue con [errores](errores.md).
