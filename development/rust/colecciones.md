# Colecciones en Rust

## Vec

Una lista que crece.

```rust
fn main() {
    let mut notas = vec![7, 9, 5];
    notas.push(10);
    notas.sort();

    println!("{notas:?}"); // [5, 7, 9, 10]
    println!("{:?}", notas.pop()); // Some(10)
    println!("{:?}", notas.get(99)); // None
    println!("{}", notas.contains(&7)); // true
}
```

`notas[99]` detendría el programa; `get` devuelve un `Option`.

## Recorrer

| Forma | Da | La lista después |
|---|---|---|
| `for n in &notas` | `&i32` | sigue igual |
| `for n in &mut notas` | `&mut i32` | se puede haber modificado |
| `for n in notas` | `i32` | ya no existe |

```rust
fn main() {
    let mut precios = vec![10, 20];
    for precio in &mut precios {
        *precio += 1;
    }
    for precio in &precios {
        print!("{precio} ");
    }
    println!();
    println!("{}", precios.len()); // 2
}
```

`*precio` llega al valor al que apunta la referencia.

## Iteradores

Transforman una colección paso a paso. No hacen nada hasta que algo los consume, como
`collect` o `sum`.

```rust
fn main() {
    let numeros = [1, 2, 3, 4, 5, 6];

    let cuadrados: Vec<i32> = numeros
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("{cuadrados:?}"); // [4, 16, 36]

    println!("{}", numeros.iter().sum::<i32>()); // 21
    println!("{:?}", numeros.iter().max()); // Some(6)
    println!("{}", numeros.iter().any(|n| *n > 5)); // true
}
```

`collect` necesita saber el tipo de destino. También puede reunir resultados y parar en
el primer error:

```rust
fn main() {
    let bien: Result<Vec<i32>, _> = "1,2,3".split(',').map(str::parse::<i32>).collect();
    let mal: Result<Vec<i32>, _> = "1,x,3".split(',').map(str::parse::<i32>).collect();
    println!("{bien:?}"); // Ok([1, 2, 3])
    println!("{}", mal.is_err()); // true
}
```

## String

Un `String` guarda texto en UTF-8. Por eso no se puede escribir `texto[0]`: una letra
puede ocupar varios bytes.

```rust
fn main() {
    let texto = String::from("año nuevo");

    println!("{}", texto.len()); // 10
    println!("{}", texto.chars().count()); // 9
    println!("{:?}", texto.chars().nth(1)); // Some('ñ')
    println!("{}", texto.replace("nuevo", "viejo")); // año viejo

    let partes: Vec<&str> = texto.split(' ').collect();
    println!("{}", partes.join("-")); // año-nuevo
    println!("{}", texto.chars().rev().collect::<String>()); // oveun oña
}
```

## HashMap

Asocia claves con valores. `entry` resuelve el caso típico de «si no está, créalo».

```rust
use std::collections::HashMap;

fn main() {
    let mut veces: HashMap<&str, u32> = HashMap::new();
    for palabra in "pan sal pan".split_whitespace() {
        *veces.entry(palabra).or_insert(0) += 1;
    }

    println!("{:?}", veces.get("pan")); // Some(2)
    println!("{}", veces.contains_key("miel")); // false

    let mut orden: Vec<_> = veces.into_iter().collect();
    orden.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{orden:?}"); // [("pan", 2), ("sal", 1)]
}
```

Un `HashMap` no guarda el orden y puede cambiar en cada ejecución. Para mostrarlo se
ordena, o se usa `BTreeMap`, que mantiene las claves ordenadas.

## Cuál elegir

| Necesitas | Usa |
|---|---|
| una lista | `Vec` |
| buscar por clave | `HashMap` |
| claves siempre ordenadas | `BTreeMap` |
| elementos sin repetir | `HashSet` |
| añadir y quitar por ambos extremos | `VecDeque` |

```rust
use std::collections::HashSet;

fn main() {
    let a: HashSet<i32> = [1, 2, 3].into();
    let b: HashSet<i32> = [2, 3, 4].into();
    let mut comunes: Vec<_> = a.intersection(&b).copied().collect();
    comunes.sort();
    println!("{comunes:?}"); // [2, 3]
}
```

## Practica

1. Calcula la media de un `Vec<f64>` y decide qué hacer si está vacío.
2. Agrupa palabras por su inicial en un `HashMap<char, Vec<String>>`.
3. Quita los repetidos de una lista conservando el orden.

Sigue con [traits y genéricos](traits_y_genericos.md).
