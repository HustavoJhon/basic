# Streams y lambdas en Java

## Lambdas

Una función sin nombre que se puede guardar o pasar a un método.

```java
void main() {
    Function<Integer, Integer> doble = n -> n * 2;
    Predicate<String> larga = texto -> texto.length() > 4;
    Supplier<String> saludo = () -> "hola";
    BinaryOperator<Integer> suma = (a, b) -> a + b;

    IO.println(doble.apply(4)); // 8
    IO.println(larga.test("sol")); // false
    IO.println(saludo.get()); // hola
    IO.println(suma.apply(2, 3)); // 5
}
```

| Interfaz | Recibe | Devuelve |
|---|---|---|
| `Function<T, R>` | `T` | `R` |
| `Predicate<T>` | `T` | `boolean` |
| `Consumer<T>` | `T` | nada |
| `Supplier<T>` | nada | `T` |

Una lambda vale para cualquier interfaz con un solo método abstracto. Si solo llama a un
método, se puede escribir `Persona::nombre` en lugar de `p -> p.nombre()`.

Las variables de fuera que usa no pueden cambiar después de asignarse.

## Streams

Procesan una colección paso a paso, describiendo qué se quiere en lugar de cómo
recorrerla.

```java
record Producto(String nombre, String tipo, double precio) {}

void main() {
    var productos = List.of(
        new Producto("Teclado", "hardware", 80),
        new Producto("Editor", "software", 30),
        new Producto("Monitor", "hardware", 200));

    List<String> caros = productos.stream()
        .filter(p -> p.precio() > 50)
        .sorted(Comparator.comparingDouble(Producto::precio).reversed())
        .map(Producto::nombre)
        .toList();
    IO.println(caros); // [Monitor, Teclado]

    double total = productos.stream().mapToDouble(Producto::precio).sum();
    IO.println(total); // 310.0
}
```

Hay tres partes: el origen (`stream()`), los pasos intermedios y una operación final.
Sin la final no se ejecuta nada. La colección original no cambia y cada stream se usa
una sola vez.

| Intermedias | Finales |
|---|---|
| `filter` elige | `toList` reúne |
| `map` transforma | `count` cuenta |
| `flatMap` transforma y aplana | `anyMatch`, `allMatch` comprueban |
| `sorted` ordena | `findFirst` da el primero |
| `distinct` quita repetidos | `reduce` combina en uno |
| `limit`, `skip` recortan | `forEach` hace algo con cada uno |

## Agrupar

```java
record Venta(String tienda, int importe) {}

void main() {
    var ventas = List.of(
        new Venta("norte", 10), new Venta("sur", 5), new Venta("norte", 7));

    Map<String, Integer> porTienda = ventas.stream()
        .collect(Collectors.groupingBy(
            Venta::tienda, TreeMap::new, Collectors.summingInt(Venta::importe)));
    IO.println(porTienda); // {norte=17, sur=5}

    String nombres = ventas.stream()
        .map(Venta::tienda)
        .distinct()
        .collect(Collectors.joining(", "));
    IO.println(nombres); // norte, sur
}
```

Otros recolectores útiles: `counting`, `averagingInt`, `toMap` y `partitioningBy`, que
separa en dos grupos.

## Rangos de números

```java
void main() {
    IO.println(IntStream.rangeClosed(1, 5).sum()); // 15
    IO.println(IntStream.range(0, 3).mapToObj(i -> "fila " + i).toList()); // [fila 0, fila 1, fila 2]
    IO.println(IntStream.of(7, 9).average().orElse(0)); // 8.0
}
```

## Optional

Un resultado que puede no existir. Obliga a pensar en ese caso, en lugar de recibir un
`null` inesperado.

```java
Optional<String> buscar(List<String> nombres, String inicio) {
    return nombres.stream().filter(n -> n.startsWith(inicio)).findFirst();
}

void main() {
    var nombres = List.of("Ada", "Grace");

    IO.println(buscar(nombres, "G").map(String::toUpperCase).orElse("nadie")); // GRACE
    IO.println(buscar(nombres, "Z").orElse("nadie")); // nadie
    buscar(nombres, "A").ifPresent(IO::println);
}
```

| Método | Hace |
|---|---|
| `orElse(x)` | el valor, o `x` |
| `orElseThrow()` | el valor, o una excepción |
| `map(f)` | transforma si hay valor |
| `ifPresent(f)` | hace algo si hay valor |

Úsalo como valor devuelto, no en campos ni parámetros. Evita `get()`, que falla si está
vacío.

## ¿Stream o bucle?

Un stream se lee bien al filtrar, transformar y reunir. Un bucle es más claro si hay que
salir a mitad, tratar excepciones comprobadas o cambiar varias cosas a la vez. No
modifiques variables externas desde `forEach`: para eso está `collect`.

`parallelStream()` solo compensa con cálculos pesados y muchos datos. Mide antes.

## Practica

1. Con una lista de palabras, obtén las que tienen más de 4 letras, en mayúsculas y
   ordenadas.
2. Cuenta cuántas palabras empiezan por cada letra con `groupingBy` y `counting`.
3. Reescribe un bucle tuyo con un stream y decide cuál se entiende mejor.

Sigue con [concurrencia](concurrencia.md).
