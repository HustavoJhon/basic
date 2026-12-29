# Control de flujo y funciones en Rust

## if

La condición va sin paréntesis y tiene que ser un `bool`: un número no vale.

```rust
fn main() {
    let nota = 8;

    if nota >= 9 {
        println!("Sobresaliente");
    } else if nota >= 6 {
        println!("Aprobado"); // Aprobado
    } else {
        println!("Suspenso");
    }

    let estado = if nota >= 6 { "pasa" } else { "repite" };
    println!("{estado}"); // pasa
}
```

`if` es una **expresión**: produce un valor. Las dos ramas deben ser del mismo tipo.

## Bucles

```rust
fn main() {
    for i in 1..=3 {
        print!("{i} ");
    }
    println!();

    for (posicion, letra) in ["a", "b"].iter().enumerate() {
        println!("{posicion}{letra}");
    }

    let mut cuenta = 3;
    while cuenta > 0 {
        cuenta -= 1;
    }
    println!("{cuenta}"); // 0
}
```

`1..3` no incluye el 3 y `1..=3` sí. Para recorrer algo, `for` es lo normal: no hay
índices que se salgan.

`loop` repite hasta un `break`, que además puede devolver un valor:

```rust
fn main() {
    let mut n = 1;
    let potencia = loop {
        n *= 2;
        if n > 100 {
            break n;
        }
    };
    println!("{potencia}"); // 128

    'filas: for fila in 1..=3 {
        for columna in 1..=3 {
            if fila * columna == 4 {
                println!("{fila} x {columna}"); // 2 x 2
                break 'filas;
            }
        }
    }
}
```

`continue` salta a la siguiente vuelta. La etiqueta `'filas` indica qué bucle se corta.

## Funciones

Los tipos de los parámetros y del resultado se escriben siempre.

```rust
fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

fn dividir(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return 0.0;
    }
    a / b
}

fn saludar(nombre: &str) {
    println!("Hola, {nombre}");
}

fn main() {
    println!("{}", sumar(2, 3)); // 5
    println!("{}", dividir(1.0, 0.0)); // 0
    saludar("Ada");
}
```

La última expresión, **sin punto y coma**, es el resultado. Con `;` se convierte en una
instrucción que no devuelve nada, y aparece el error `mismatched types`. `return` se
reserva para salir antes de tiempo.

## Bloques

Unas llaves también son una expresión. Lo de dentro no se ve desde fuera.

```rust
fn main() {
    let area = {
        let ancho = 4;
        let alto = 3;
        ancho * alto
    };
    println!("{area}"); // 12
}
```

## Closures

Funciones sin nombre que pueden usar las variables de su alrededor.

```rust
fn main() {
    let impuesto = 10;
    let con_impuesto = |precio: i32| precio + precio * impuesto / 100;
    println!("{}", con_impuesto(200)); // 220
}
```

Se usan sobre todo con los iteradores de [colecciones](colecciones.md).

## Practica

1. Escribe FizzBuzz del 1 al 20.
2. Escribe `es_primo(n: u32) -> bool`.
3. Escribe `factorial(n: u64) -> u64` con un bucle y luego de forma recursiva.

Sigue con [ownership](ownership.md).
