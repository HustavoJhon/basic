# Préstamos y slices en Rust

Una referencia permite usar un valor sin ser su dueño. Tomar una se llama **prestar**.

```rust
fn longitud(texto: &String) -> usize {
    texto.len()
}

fn main() {
    let nombre = String::from("Ada");
    let largo = longitud(&nombre); // se presta
    println!("{nombre}: {largo}"); // Ada: 3
}
```

`nombre` sigue siendo válido porque nunca cambió de dueño.

## Préstamo mutable

```rust
fn exclamar(texto: &mut String) {
    texto.push('!');
}

fn main() {
    let mut saludo = String::from("Hola");
    exclamar(&mut saludo);
    println!("{saludo}"); // Hola!
}
```

`mut` aparece en los tres sitios: en la variable, al prestarla y en el parámetro. Quien
llama ve que el valor puede cambiar.

## La regla

En un mismo momento puede haber:

- **muchas referencias de lectura** (`&T`), o
- **una sola de escritura** (`&mut T`),

pero no las dos cosas. Nadie lee un dato mientras otro lo cambia.

```rust
fn main() {
    let mut notas = vec![7, 9];

    let primera = &notas[0];
    // notas.push(10); // error: `primera` todavía se usa más abajo
    println!("{primera}"); // 7

    notas.push(10); // el préstamo ya terminó
    println!("{}", notas.len()); // 3
}
```

`push` puede trasladar la lista a otro lugar de la memoria y `primera` apuntaría a algo
que ya no existe. Un préstamo dura hasta su **último uso**, no hasta el final del bloque.

## Referencias colgantes

No se puede devolver una referencia a algo que muere en la función:

```rust
// fn crear() -> &String { let s = String::from("hola"); &s } // no compila

fn crear() -> String {
    String::from("hola")
}

fn main() {
    println!("{}", crear()); // hola
}
```

La solución es devolver el valor y ceder su propiedad.

## Slices

Un slice es una vista de una parte de una colección. No copia nada.

```rust
fn primera_palabra(texto: &str) -> &str {
    texto.split_whitespace().next().unwrap_or("")
}

fn suma(numeros: &[i32]) -> i32 {
    numeros.iter().sum()
}

fn main() {
    let frase = String::from("hola mundo cruel");
    println!("{}", primera_palabra(&frase)); // hola
    println!("{}", &frase[5..10]); // mundo

    let numeros = vec![1, 2, 3, 4];
    println!("{}", suma(&numeros[1..3])); // 5
}
```

Los índices de un texto cuentan **bytes**, no letras. `ñ` ocupa dos, y cortar por la
mitad de un carácter detiene el programa. Para ir letra a letra se usa `chars()`.

## Qué pedir en los parámetros

| En lugar de | Pide | Porque acepta |
|---|---|---|
| `&String` | `&str` | `String`, partes de un texto y literales |
| `&Vec<T>` | `&[T]` | `Vec`, arreglos y partes de ambos |

La función `longitud` del principio estaría mejor con `&str`. En los structs, en cambio,
lo normal es guardar valores propios, como `String`.

## Practica

1. Escribe `contar_vocales(texto: &str) -> usize`.
2. Escribe `duplicar(numeros: &mut [i32])` que multiplique cada número por dos.
3. Descomenta el `push` del ejemplo y lee el error entero.

Sigue con [structs y métodos](structs_y_metodos.md).
