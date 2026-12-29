# Ownership en Rust

Todo programa pide memoria y tiene que devolverla. Unos lenguajes usan un recolector de
basura; otros se lo dejan al programador. Rust sigue tres reglas que comprueba al
compilar:

1. Cada valor tiene un **dueño**, que es una variable.
2. Solo hay un dueño a la vez.
3. Cuando el dueño sale de su bloque, el valor se libera.

```rust
fn main() {
    {
        let texto = String::from("hola");
        println!("{texto}"); // hola
    } // aquí se libera la memoria de `texto`
}
```

## Mover

Asignar un `String` a otra variable no lo copia: cambia de dueño.

```rust
fn main() {
    let a = String::from("hola");
    let b = a; // `b` es el nuevo dueño

    // println!("{a}"); // error: borrow of moved value: `a`
    println!("{b}"); // hola
}
```

Si ambas siguieran siendo válidas, la misma memoria se liberaría dos veces. Rust evita
el problema invalidando `a`.

Lo mismo pasa al dar un valor a una función:

```rust
fn guardar(texto: String) {
    println!("Guardado: {texto}");
} // `texto` se libera aquí

fn crear() -> String {
    String::from("nuevo") // sale de la función con su contenido
}

fn main() {
    let nota = String::from("comprar pan");
    guardar(nota);
    // guardar(nota); // error: `nota` ya se movió

    let otra = crear();
    println!("{otra}"); // nuevo
}
```

## Tipos que se copian

Los números, `bool`, `char` y las tuplas formadas por ellos son `Copy`: al asignarlos se
duplican, porque hacerlo no cuesta nada.

```rust
fn main() {
    let x = 5;
    let y = x;
    println!("{x} {y}"); // 5 5
}
```

| Se mueven | Se copian |
|---|---|
| `String`, `Vec<T>`, `Box<T>` | `i32`, `f64`, `bool`, `char` |
| structs, salvo que se indique | `&T`, las referencias compartidas |

## Clonar

`clone` hace una copia completa y deja dos dueños de dos valores distintos.

```rust
fn main() {
    let a = String::from("hola");
    let b = a.clone();
    println!("{a} {b}"); // hola hola
}
```

Es correcto, aunque copia todos los datos. Muchas veces se escribe solo para callar al
compilador, cuando bastaba con un [préstamo](prestamos_y_slices.md).

## Drop: liberar algo más que memoria

El mismo mecanismo cierra archivos y conexiones. No hay que acordarse de hacerlo.

```rust
struct Conexion(&'static str);

impl Drop for Conexion {
    fn drop(&mut self) {
        println!("Cierra {}", self.0);
    }
}

fn main() {
    let _a = Conexion("a");
    let b = Conexion("b");
    drop(b); // se cierra antes de tiempo
    println!("Fin"); // Fin
}
```

Escribe `Cierra b`, `Fin` y `Cierra a`.

## Qué hacer ante «value moved»

Pregúntate qué necesita la función:

1. **Solo leer**: pásale una referencia, `&valor`. Es lo más habitual.
2. **Modificar**: pásale `&mut valor`.
3. **Quedárselo**: muévelo, y no lo uses después.
4. **Su propia copia**: `valor.clone()`.

## Practica

1. Escribe una función que reciba un `String` y lo devuelva con «!» al final.
2. Provoca el error de `guardar(nota)` dos veces y arréglalo con `clone`.
3. Predice qué líneas compilan si cambias `String` por `i32` en el ejemplo de mover.

Sigue con [préstamos y slices](prestamos_y_slices.md).
