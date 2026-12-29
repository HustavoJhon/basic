# Traits y genéricos en Rust

Un trait describe un comportamiento que pueden compartir tipos distintos. Se parece a
una interfaz de otros lenguajes.

```rust
trait Resumen {
    fn autor(&self) -> String;

    fn resumir(&self) -> String {
        format!("Leer más de {}", self.autor())
    }
}

struct Articulo {
    titulo: String,
    autor: String,
}

struct Mensaje {
    usuario: String,
}

impl Resumen for Articulo {
    fn autor(&self) -> String {
        self.autor.clone()
    }

    fn resumir(&self) -> String {
        format!("{}, por {}", self.titulo, self.autor)
    }
}

impl Resumen for Mensaje {
    fn autor(&self) -> String {
        format!("@{}", self.usuario)
    }
}

fn main() {
    let articulo = Articulo {
        titulo: "Rust".into(),
        autor: "Ada".into(),
    };
    let mensaje = Mensaje {
        usuario: "alan".into(),
    };
    println!("{}", articulo.resumir()); // Rust, por Ada
    println!("{}", mensaje.resumir()); // Leer más de @alan
}
```

`resumir` tiene una versión por defecto que cada tipo puede reemplazar.

## Funciones genéricas

`T` es un tipo cualquiera; lo que va detrás de `:` es lo que se le exige.

```rust
use std::fmt::Display;

fn mayor<T: PartialOrd + Copy>(lista: &[T]) -> Option<T> {
    let mut mayor = *lista.first()?;
    for &elemento in lista {
        if elemento > mayor {
            mayor = elemento;
        }
    }
    Some(mayor)
}

fn mostrar(valor: &impl Display) -> String {
    format!("<{valor}>")
}

fn main() {
    println!("{:?}", mayor(&[3, 9, 4])); // Some(9)
    println!("{:?}", mayor(&[1.5, 0.2])); // Some(1.5)
    println!("{}", mostrar(&"hola")); // <hola>
}
```

`&impl Display` es una forma corta de escribir lo mismo. Con varias condiciones se lee
mejor `where T: Display + Clone` al final de la firma.

El compilador genera una versión para cada tipo usado, así que no son más lentas que
escribirlas a mano.

## Tipos genéricos

```rust
struct Pila<T> {
    elementos: Vec<T>,
}

impl<T> Pila<T> {
    fn nueva() -> Self {
        Self {
            elementos: Vec::new(),
        }
    }

    fn apilar(&mut self, elemento: T) {
        self.elementos.push(elemento);
    }

    fn sacar(&mut self) -> Option<T> {
        self.elementos.pop()
    }
}

fn main() {
    let mut pila = Pila::nueva();
    pila.apilar("a");
    pila.apilar("b");
    println!("{:?}", pila.sacar()); // Some("b")
}
```

`Vec<T>`, `Option<T>` y `Result<T, E>` son esto mismo.

## dyn: mezclar tipos distintos

Una lista solo admite un tipo. Para guardar varios que comparten un trait se usa
`Box<dyn Trait>`, que decide a qué método llamar al ejecutar.

```rust
trait Figura {
    fn area(&self) -> f64;
}

struct Cuadrado(f64);
struct Rectangulo(f64, f64);

impl Figura for Cuadrado {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Figura for Rectangulo {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
}

fn main() {
    let figuras: Vec<Box<dyn Figura>> =
        vec![Box::new(Cuadrado(2.0)), Box::new(Rectangulo(3.0, 4.0))];
    let total: f64 = figuras.iter().map(|figura| figura.area()).sum();
    println!("{total}"); // 16
}
```

| | Genérico `T: Trait` | `dyn Trait` |
|---|---|---|
| Se decide | al compilar | al ejecutar |
| Lista con tipos mezclados | no | sí |

Si el conjunto de tipos es fijo y conocido, un [enum](enums_y_pattern_matching.md) suele
ser más simple.

## Traits de la biblioteca estándar

| Trait | Se usa para |
|---|---|
| `Display` | mostrar con `{}` |
| `From`, `Into` | convertir entre tipos |
| `Default` | valor por defecto |
| `Iterator` | recorrer con `for` |
| `Add`, `Mul` | operadores `+` y `*` |

```rust
struct CuentaAtras(u32);

impl Iterator for CuentaAtras {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}

fn main() {
    let numeros: Vec<u32> = CuentaAtras(3).collect();
    println!("{numeros:?}"); // [3, 2, 1]
    println!("{}", CuentaAtras(4).map(|n| n * 2).sum::<u32>()); // 20
}
```

Con solo escribir `next` se obtienen `map`, `filter`, `sum` y los demás.

## Practica

1. Implementa `Display` para un struct `Punto`.
2. Implementa `From<(i32, i32)>` para `Punto` y créalo con `.into()`.
3. Añade un `Circulo` a la lista de figuras.

Sigue con [lifetimes](lifetimes.md).
