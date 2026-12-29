# Rust

Lenguaje compilado que garantiza la seguridad de la memoria sin recolector de basura. Se
usa en herramientas de terminal, servicios, sistemas y WebAssembly. La aplicación
[BASIC](../../tui/README.md) de este repositorio está escrita en Rust.

## Orden de lectura

1. [Primeros pasos](primeros_pasos.md): instalar, Cargo y el primer programa.
2. [Variables y tipos](variables_y_tipos.md): `let`, `mut`, números, texto y tuplas.
3. [Control de flujo y funciones](control_de_flujo_y_funciones.md): `if`, bucles y retorno.
4. [Ownership](ownership.md): quién es el dueño de cada valor.
5. [Préstamos y slices](prestamos_y_slices.md): usar un valor sin quedárselo.
6. [Structs y métodos](structs_y_metodos.md): agrupar datos con su comportamiento.
7. [Enums y pattern matching](enums_y_pattern_matching.md): `match`, `Option` y estados.
8. [Errores](errores.md): `Result`, el operador `?` y pruebas.
9. [Colecciones](colecciones.md): `Vec`, `String`, `HashMap` e iteradores.
10. [Traits y genéricos](traits_y_genericos.md): comportamiento compartido.
11. [Lifetimes](lifetimes.md): cuánto vive una referencia.
12. [Concurrencia y async](concurrencia_y_async.md): hilos, canales y futuros.

Las lecciones 4 y 5 son lo que distingue a Rust. Merece la pena repetirlas: casi todo lo
demás se apoya en ellas.

## Cómo probar los ejemplos

Cada bloque es un programa completo de la edición 2024. Pégalo en `src/main.rs` de un
proyecto de Cargo y ejecuta `cargo run`, o úsalo en el
[Playground](https://play.rust-lang.org) sin instalar nada.

## Para ampliar

- [El libro de Rust](https://doc.rust-lang.org/book/), la guía oficial.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/), ejemplos cortos.
- [Rustlings](https://github.com/rust-lang/rustlings), ejercicios para corregir.
