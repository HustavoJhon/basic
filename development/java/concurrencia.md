# Concurrencia en Java

Un hilo ejecuta código a la vez que otros. Sirve para dos cosas: aprovechar varios
núcleos al calcular y no quedarse parado mientras se espera a la red o al disco.

## Un hilo

```java
void main() throws InterruptedException {
    Thread hilo = Thread.ofVirtual().start(() -> IO.println("Desde otro hilo"));
    hilo.join(); // espera a que termine
    IO.println("Fin"); // Fin
}
```

Desde Java 21 hay dos clases:

| | De plataforma | Virtual |
|---|---|---|
| Lo gestiona | el sistema operativo | la JVM |
| Cuántos caben | miles | millones |
| Para | cálculos largos | esperas: red, disco, bases de datos |

## Ejecutores

En la práctica no se crean hilos a mano. Se entregan tareas a un `ExecutorService` y cada
una devuelve un `Future`, un resultado que llegará.

```java
String consultar(String nombre) throws InterruptedException {
    Thread.sleep(200); // simula una espera de red
    return "respuesta de " + nombre;
}

void main() throws Exception {
    long inicio = System.nanoTime();

    try (var ejecutor = Executors.newVirtualThreadPerTaskExecutor()) {
        Future<String> a = ejecutor.submit(() -> consultar("a"));
        Future<String> b = ejecutor.submit(() -> consultar("b"));
        IO.println(a.get()); // respuesta de a
        IO.println(b.get()); // respuesta de b
    }

    long ms = (System.nanoTime() - inicio) / 1_000_000;
    IO.println(ms < 390); // true
}
```

Las dos esperas coinciden: tarda unos 200 ms y no 400. Al salir del `try` se espera a
todas las tareas y se cierra el ejecutor.

Para cálculos pesados se usa un número fijo de hilos, tantos como núcleos:

```java
long sumar(int desde, int hasta) {
    long suma = 0;
    for (int i = desde; i <= hasta; i++) suma += i;
    return suma;
}

void main() throws Exception {
    int nucleos = Runtime.getRuntime().availableProcessors();
    try (var ejecutor = Executors.newFixedThreadPool(nucleos)) {
        List<Callable<Long>> partes = List.of(
            () -> sumar(1, 500), () -> sumar(501, 1000));

        long total = 0;
        for (Future<Long> parte : ejecutor.invokeAll(partes)) {
            total += parte.get();
        }
        IO.println(total); // 500500
    }
}
```

## Errores en una tarea

La excepción no se ve hasta llamar a `get`, que la envuelve:

```java
void main() throws InterruptedException {
    try (var ejecutor = Executors.newVirtualThreadPerTaskExecutor()) {
        Future<String> tarea = ejecutor.submit(() -> {
            if (true) throw new IllegalStateException("sin red");
            return "bien";
        });
        try {
            IO.println(tarea.get());
        } catch (ExecutionException error) {
            IO.println(error.getCause().getMessage()); // sin red
        }
    }
}
```

Si nunca llamas a `get`, el fallo pasa inadvertido. `get(2, TimeUnit.SECONDS)` pone
además un límite a la espera.

## Datos compartidos

`contador++` son tres pasos: leer, sumar y guardar. Si dos hilos se cruzan, se pierde
una suma. Es una **condición de carrera**, y no falla siempre, lo que la hace difícil de
encontrar.

```java
void main() {
    var contador = new AtomicInteger();
    var visitas = new ConcurrentHashMap<String, Integer>();

    try (var ejecutor = Executors.newVirtualThreadPerTaskExecutor()) {
        for (int i = 0; i < 1000; i++) {
            ejecutor.submit(() -> {
                contador.incrementAndGet();
                visitas.merge("inicio", 1, Integer::sum);
            });
        }
    }

    IO.println(contador.get()); // 1000
    IO.println(visitas); // {inicio=1000}
}
```

Con un `int` normal y un `HashMap`, el resultado sería distinto en cada ejecución.

Si hay que cambiar varios datos juntos, se protege el bloque con un cerrojo:

```java
class Cuenta {
    private final Lock cerrojo = new ReentrantLock();
    private int saldo = 100;

    boolean retirar(int cantidad) {
        cerrojo.lock();
        try {
            if (saldo < cantidad) return false;
            saldo -= cantidad;
            return true;
        } finally {
            cerrojo.unlock();
        }
    }
}

void main() throws Exception {
    var cuenta = new Cuenta();
    var logrados = new AtomicInteger();
    try (var ejecutor = Executors.newFixedThreadPool(4)) {
        for (int i = 0; i < 50; i++) {
            ejecutor.submit(() -> {
                if (cuenta.retirar(10)) logrados.incrementAndGet();
            });
        }
    }
    IO.println(logrados.get()); // 10
}
```

`unlock` va en `finally` para que un error no deje el cerrojo puesto. `synchronized`
consigue lo mismo con menos código y sin tener que soltarlo a mano.

## De más a menos recomendable

1. No compartir: cada tarea trabaja con lo suyo y devuelve un resultado.
2. Compartir datos que no cambian, como los [records](records_y_enums.md).
3. Usar clases preparadas: `AtomicInteger`, `ConcurrentHashMap`, `BlockingQueue`.
4. Usar cerrojos, con bloques cortos. Si se toman dos, siempre en el mismo orden para no
   quedarse esperando uno al otro.

## Practica

1. Simula diez descargas con `Thread.sleep` y compara el tiempo en serie y a la vez.
2. Cambia `AtomicInteger` por un campo `int` y ejecuta varias veces.
3. Busca los primos hasta un millón repartiendo el rango entre los núcleos.

Repasa la ruta en el [índice de Java](README.md). Para continuar, haz un proyecto con
Maven y pruebas con [JUnit](https://junit.org), y después
[Spring Boot](https://spring.io/projects/spring-boot).
