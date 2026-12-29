# Lifetimes en Rust

El lifetime es el tiempo durante el que una referencia es válida. El compilador lo
comprueba siempre; solo hay que escribirlo cuando no puede deducirlo.

```rust
fn main() {
    let referencia;
    let externo = String::from("vive hasta el final");
    {
        let _interno = String::from("muere aquí");
        // referencia = &_interno; // error: no vive lo suficiente
        referencia = &externo;
    }
    println!("{referencia}"); // vive hasta el final
}
```

## Cuando hay que anotarlo

Si una función recibe dos referencias y devuelve una, ¿de cuál depende el resultado? Eso
es lo que se escribe con `'a`.

```rust
fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let uno = String::from("manzana");
    let resultado;
    {
        let dos = String::from("pera");
        resultado = mas_largo(&uno, &dos).to_string();
    }
    println!("{resultado}"); // manzana
}
```

La firma dice: «el resultado vale mientras valgan **ambos** textos». Por eso, sin el
`to_string`, usarlo después del bloque no compilaría: podría apuntar a `dos`.

`'a` no alarga la vida de nada. Solo describe una relación para que el compilador la
compruebe.

Si el resultado depende de un único parámetro, solo ese lleva la marca:

```rust
fn quitar_prefijo<'a>(texto: &'a str, prefijo: &str) -> &'a str {
    texto.strip_prefix(prefijo).unwrap_or(texto)
}

fn main() {
    println!("{}", quitar_prefijo("sr. Alan", "sr. ")); // Alan
}
```

## Cuando no hace falta

La mayoría de las funciones se escriben sin lifetimes gracias a la **elisión**:

1. Cada referencia de entrada tiene el suyo.
2. Si solo hay una, el resultado usa el de esa.
3. En un método con `&self`, el resultado usa el de `self`.

`fn primera_palabra(texto: &str) -> &str` cumple la segunda regla.

## Structs con referencias

Un struct que guarda una referencia no puede vivir más que el dato prestado.

```rust
struct Analizador<'a> {
    texto: &'a str,
}

impl<'a> Analizador<'a> {
    fn palabras(&self) -> Vec<&'a str> {
        self.texto.split_whitespace().collect()
    }
}

fn main() {
    let documento = String::from("uno dos tres");
    let analizador = Analizador { texto: &documento };
    println!("{:?}", analizador.palabras()); // ["uno", "dos", "tres"]
}
```

Es útil para objetos que duran poco, como este. Para datos que se guardan, usa `String`:
el struct será dueño de lo suyo y no habrá lifetimes que arrastrar.

## 'static

Es válido durante todo el programa. Los textos escritos en el código lo son.

```rust
fn dia(numero: u8) -> &'static str {
    match numero {
        6 | 7 => "fin de semana",
        _ => "laborable",
    }
}

fn main() {
    println!("{}", dia(6)); // fin de semana
}
```

Si el compilador sugiere añadir `'static` para resolver un error, casi siempre lo que
falta es devolver un valor propio.

## Ante un error de lifetimes

1. ¿Se devuelve algo creado dentro de la función? Devuelve el valor, no la referencia.
2. ¿Un struct guarda un préstamo sin necesidad? Usa `String` o `Vec`.
3. ¿El dueño muere antes? Decláralo fuera del bloque.
4. ¿El dato es pequeño? Un `clone` puede ser la solución más clara.

## Practica

1. Escribe `mas_corto` con la misma idea.
2. Quita los `'a` de `mas_largo` y lee la explicación del compilador.
3. Añade a `Analizador` un método que devuelva la palabra más larga.

Sigue con [concurrencia y async](concurrencia_y_async.md).
