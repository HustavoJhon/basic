# Primeros pasos con Rust

Rust se compila: el código se traduce a un ejecutable antes de usarlo. El compilador es
estricto, pero sus mensajes suelen decir qué falla y cómo arreglarlo.

## Instalar

La forma oficial es [rustup](https://rustup.rs), que instala el compilador `rustc` y
Cargo, la herramienta del día a día.

```bash
rustc --version
cargo --version
rustup update          # actualizar
```

## Crear un proyecto

```bash
cargo new hola
cd hola
cargo run
```

```text
hola/
├── Cargo.toml     # nombre, edición y dependencias
└── src/
    └── main.rs    # punto de entrada
```

## El primer programa

```rust
fn main() {
    let nombre = "Ada";
    println!("Hola, {nombre}"); // Hola, Ada
    println!("{} + {} = {}", 2, 3, 2 + 3); // 2 + 3 = 5
}
```

- `fn main()` es donde empieza el programa.
- `println!` lleva `!` porque es una **macro**: genera código al compilar.
- `{nombre}` inserta una variable. Con `{}` se insertan los valores que siguen.
- Las instrucciones terminan en `;`.

## Comandos de Cargo

| Comando | Para |
|---|---|
| `cargo check` | comprobar que compila, sin crear el ejecutable |
| `cargo run` | compilar y ejecutar |
| `cargo test` | ejecutar las pruebas |
| `cargo fmt` | dar formato |
| `cargo clippy` | recibir consejos sobre el código |
| `cargo add serde` | añadir una dependencia |
| `cargo build --release` | compilar optimizado, en `target/release/` |

`cargo check` es el más rápido y el que más se repite. La carpeta `target/` no se sube a
Git; `Cargo.lock`, en una aplicación, sí.

## Leer un error

```text
error[E0384]: cannot assign twice to immutable variable `edad`
 --> src/main.rs:3:5
  |
2 |     let edad = 36;
  |         ---- first assignment to `edad`
3 |     edad = 37;
  |     ^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut edad = 36;
  |         +++
```

Tiene tres partes: qué pasa, dónde y una propuesta. `rustc --explain E0384` da una
explicación más larga.

## Mostrar valores para depurar

```rust
fn main() {
    let notas = [7, 9, 5];
    println!("{notas:?}"); // [7, 9, 5]
    println!("{:.2}", 3.14159); // 3.14

    let doble = dbg!(notas[0] * 2); // escribe archivo, línea y valor
    println!("{doble}"); // 14
}
```

`{:?}` muestra listas y estructuras, que no admiten `{}`.

## Practica

1. Crea el proyecto y cambia el saludo por el tuyo.
2. Quita un `;` y lee el error completo.
3. Muestra el área de un rectángulo de 4 por 3 con la frase «Área: 12».

Sigue con [variables y tipos](variables_y_tipos.md).
