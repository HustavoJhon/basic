# Structs y métodos en Rust

Un struct agrupa datos relacionados con un nombre para cada uno.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Usuario {
    nombre: String,
    edad: u32,
    activo: bool,
}

fn main() {
    let nombre = String::from("Ada");
    let ada = Usuario {
        nombre, // igual que `nombre: nombre`
        edad: 36,
        activo: true,
    };
    let inactiva = Usuario {
        activo: false,
        ..ada.clone() // el resto, de aquí
    };

    println!("{} {}", ada.nombre, ada.edad); // Ada 36
    println!("{}", ada == inactiva); // false
    println!("{inactiva:?}"); // Usuario { nombre: "Ada", edad: 36, activo: false }
}
```

Para cambiar un campo, toda la variable debe ser `mut`.

## derive

Genera código habitual sin escribirlo:

| Derivación | Permite |
|---|---|
| `Debug` | mostrarlo con `{:?}` |
| `Clone` | copiarlo con `.clone()` |
| `Copy` | copiarlo al asignar, si todos sus campos se copian |
| `PartialEq` | comparar con `==` |
| `Default` | crearlo con valores por defecto |

## Métodos

Van en un bloque `impl`. El primer parámetro dice qué hace con el valor:

- `&self`, solo lee;
- `&mut self`, modifica;
- `self`, lo consume: después ya no se puede usar.

```rust
struct Cuenta {
    titular: String,
    saldo: i64,
}

impl Cuenta {
    fn nueva(titular: &str) -> Self {
        Self {
            titular: titular.to_string(),
            saldo: 0,
        }
    }

    fn saldo(&self) -> i64 {
        self.saldo
    }

    fn ingresar(&mut self, cantidad: i64) {
        self.saldo += cantidad;
    }

    fn cerrar(self) -> String {
        format!("{} retira {}", self.titular, self.saldo)
    }
}

fn main() {
    let mut cuenta = Cuenta::nueva("Ada");
    cuenta.ingresar(50);
    println!("{}", cuenta.saldo()); // 50
    println!("{}", cuenta.cerrar()); // Ada retira 50
    // cuenta.saldo(); // error: `cerrar` consumió la cuenta
}
```

`nueva` no recibe `self`: es una **función asociada** y se llama con `::`. Hace de
constructor, que Rust no tiene como tal. El nombre habitual en inglés es `new`.

## Módulos y visibilidad

Todo es privado fuera de su módulo salvo lo marcado con `pub`. Con los campos privados,
la única forma de cambiar un dato es pasar por sus métodos.

```rust
mod banco {
    #[derive(Default)]
    pub struct Caja {
        total: u32,
    }

    impl Caja {
        pub fn meter(&mut self, cantidad: u32) {
            self.total += cantidad;
        }

        pub fn total(&self) -> u32 {
            self.total
        }
    }
}

use banco::Caja;

fn main() {
    let mut caja = Caja::default();
    caja.meter(20);
    // caja.total = 1_000; // error: el campo es privado
    println!("{}", caja.total()); // 20
}
```

En un proyecto, `mod banco;` en `main.rs` carga el archivo `src/banco.rs`.

## Structs tupla

Dan un tipo propio a un valor sencillo, para no confundirlo con otro.

```rust
struct Metros(f64);
struct Segundos(f64);

fn velocidad(distancia: Metros, tiempo: Segundos) -> f64 {
    distancia.0 / tiempo.0
}

fn main() {
    println!("{}", velocidad(Metros(100.0), Segundos(8.0))); // 12.5
}
```

Cambiar el orden de los argumentos no compilaría.

## Practica

1. Crea `Rectangulo` con `area`, `perimetro` y `es_cuadrado`.
2. Añade `retirar` a `Cuenta`, que devuelva `false` si no hay saldo.
3. Mueve `Cuenta` a su propio archivo.

Sigue con [enums y pattern matching](enums_y_pattern_matching.md).
