# Variables y tipos en Rust

Las variables no cambian salvo que se pida con `mut`. Así se ve de un vistazo qué puede
variar.

```rust
const MAXIMO: u32 = 100;

fn main() {
    let nombre = "Ada"; // no cambia
    let mut puntos = 10; // puede cambiar
    puntos += 5;

    println!("{nombre}: {puntos} de {MAXIMO}"); // Ada: 15 de 100
}
```

`const` necesita el tipo y un valor conocido al compilar. Se escribe en mayúsculas.

## Shadowing

Repetir `let` crea otra variable con el mismo nombre, incluso de otro tipo.

```rust
fn main() {
    let edad = " 36 ";
    let edad = edad.trim();
    let edad: u32 = edad.parse().unwrap();
    println!("{}", edad + 1); // 37
}
```

Va bien para transformar un dato sin inventar `edad_texto` y `edad_numero`.

## Tipos escalares

| Tipo | Valores |
|---|---|
| `i8`, `i16`, `i32`, `i64`, `i128` | enteros con signo; `i32` por defecto |
| `u8`, `u16`, `u32`, `u64`, `u128` | enteros sin signo |
| `usize` | tamaños e índices |
| `f32`, `f64` | decimales; `f64` por defecto |
| `bool` | `true` o `false` |
| `char` | un carácter Unicode, con comillas simples |

El compilador deduce el tipo. Se anota cuando hay dudas, como en `parse`.

## Números

```rust
fn main() {
    println!("{}", 7 / 2); // 3
    println!("{}", 7.0 / 2.0); // 3.5
    println!("{}", 7 % 2); // 1
    println!("{}", 2_i32.pow(5)); // 32

    let cantidad: i32 = 3;
    let precio: f64 = 1.5;
    println!("{}", f64::from(cantidad) * precio); // 4.5
}
```

Dos enteros dan una división entera. No hay conversiones automáticas: `cantidad *
precio` no compila porque mezcla `i32` y `f64`.

Si un entero se sale de su rango, el programa se detiene en modo desarrollo. En
`--release`, por defecto, da la vuelta en silencio. Para tratarlo de forma explícita:

```rust
fn main() {
    let grande: u8 = 250;
    println!("{:?}", grande.checked_add(10)); // None
    println!("{}", grande.saturating_add(10)); // 255
    println!("{:?}", u8::try_from(300_i32).is_err()); // true
}
```

`300 as u8` también convierte, pero recorta sin avisar y da 44. Es preferible `try_from`.

## Texto: &str y String

```rust
fn main() {
    let fijo: &str = "hola"; // vista de un texto que ya existe
    let mut propio: String = String::from("hola"); // texto propio que puede crecer
    propio.push_str(" mundo");

    println!("{fijo} / {propio}"); // hola / hola mundo
    println!("{}", propio.to_uppercase()); // HOLA MUNDO
    println!("{}", format!("{fijo}-{}", 1)); // hola-1
}
```

Por ahora basta con esto: lo escrito entre comillas es `&str`; lo que se construye o se
guarda, `String`. El motivo está en [ownership](ownership.md).

## Tuplas y arreglos

```rust
fn main() {
    let punto: (i32, f64) = (3, 4.5);
    let (x, y) = punto;
    println!("{x} {y} {}", punto.0); // 3 4.5 3

    let dias: [&str; 3] = ["lun", "mar", "mié"];
    println!("{} de {}", dias[0], dias.len()); // lun de 3
}
```

Un arreglo tiene tamaño fijo. Leer una posición que no existe detiene el programa, nunca
devuelve basura. Para listas que crecen está [`Vec`](colecciones.md).

## Practica

1. Convierte 25 °C a Fahrenheit con `f64`.
2. Lee `"12"` y `"30"` como números y muestra su suma.
3. Suma 1 a `255_u8` con `checked_add`, `saturating_add` y `wrapping_add`.

Sigue con [control de flujo y funciones](control_de_flujo_y_funciones.md).
