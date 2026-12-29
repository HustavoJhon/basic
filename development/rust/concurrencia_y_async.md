# Concurrencia y async en Rust

Las reglas de [ownership](ownership.md) también valen entre hilos: dos hilos que
modifican el mismo dato sin control es un error de compilación.

## Hilos

```rust
use std::thread;

fn main() {
    let numeros = vec![1, 2, 3];

    let hilo = thread::spawn(move || numeros.iter().sum::<i32>());

    println!("{}", hilo.join().unwrap()); // 6
}
```

- `move` entrega `numeros` al hilo, que podría durar más que la función.
- `join` espera a que termine y devuelve su resultado, o un error si entró en pánico.

Con `thread::scope` los hilos acaban antes de salir del bloque, así que pueden tomar
datos prestados:

```rust
use std::thread;

fn main() {
    let numeros = [1, 2, 3, 4];
    let (izquierda, derecha) = numeros.split_at(2);

    let total = thread::scope(|ambito| {
        let a = ambito.spawn(|| izquierda.iter().sum::<i32>());
        let b = ambito.spawn(|| derecha.iter().sum::<i32>());
        a.join().unwrap() + b.join().unwrap()
    });

    println!("{total}"); // 10
}
```

## Canales

Los hilos se envían mensajes en lugar de compartir memoria. Lo enviado cambia de dueño.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (emisor, receptor) = mpsc::channel();

    for id in 1..=3 {
        let emisor = emisor.clone();
        thread::spawn(move || emisor.send(id * 10).unwrap());
    }
    drop(emisor); // sin esto, el receptor esperaría para siempre

    let mut recibidos: Vec<i32> = receptor.iter().collect();
    recibidos.sort();
    println!("{recibidos:?}"); // [10, 20, 30]
}
```

Se ordena porque los hilos no terminan en un orden fijo.

## Compartir estado

`Mutex` deja pasar a uno cada vez y `Arc` permite varios dueños entre hilos.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let contador = Arc::new(Mutex::new(0));

    let hilos: Vec<_> = (0..8)
        .map(|_| {
            let contador = Arc::clone(&contador);
            thread::spawn(move || {
                for _ in 0..100 {
                    *contador.lock().unwrap() += 1;
                }
            })
        })
        .collect();

    for hilo in hilos {
        hilo.join().unwrap();
    }
    println!("{}", *contador.lock().unwrap()); // 800
}
```

El dato está dentro del `Mutex`: no hay forma de tocarlo sin bloquear. Se desbloquea
solo cuando la guarda de `lock` sale de su ámbito.

| Herramienta | Para |
|---|---|
| `mpsc::channel` | repartir trabajo y recoger resultados |
| `Arc<Mutex<T>>` | un dato que varios modifican |
| `Arc<RwLock<T>>` | muchas lecturas y pocas escrituras |
| `AtomicUsize` | un contador sencillo |

## Send y Sync

Son dos marcas que el compilador pone solo:

- `Send`: se puede mover a otro hilo.
- `Sync`: se puede usar desde varios a la vez.

`Rc`, por ejemplo, no es `Send`. Si lo mandas a un hilo, el compilador lo rechaza y la
solución suele ser `Arc`.

## async y await

Los hilos sirven para calcular en paralelo. Para miles de esperas de red es más ligero
`async`: muchas tareas se turnan en unos pocos hilos.

Una función `async` devuelve un **futuro**, que no hace nada hasta que se espera. Rust no
incluye quien los ejecute; lo más usado es [Tokio](https://tokio.rs):

```bash
cargo add tokio --features full
```

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn consultar(nombre: &str) -> String {
    sleep(Duration::from_millis(200)).await;
    format!("respuesta de {nombre}")
}

#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(consultar("uno"), consultar("dos"));
    println!("{a}, {b}"); // respuesta de uno, respuesta de dos
}
```

`join!` hace coincidir las dos esperas: tarda unos 200 ms y no 400.

Dentro de `async` no se debe bloquear: ni `std::thread::sleep` ni cálculos largos, porque
detienen a las demás tareas del hilo. Para eso está `tokio::task::spawn_blocking`.

## Practica

1. Suma un millón de números repartidos en cuatro hilos con `thread::scope`.
2. Quita el `drop(emisor)` y observa qué ocurre. Sal con `Ctrl+C`.
3. Cambia el contador con `Mutex` por un `AtomicUsize`.

Repasa la ruta en el [índice de Rust](README.md). Para seguir, lee el código de
[BASIC](../../tui/README.md) o escribe una herramienta de terminal pequeña.
