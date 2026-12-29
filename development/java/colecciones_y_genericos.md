# Colecciones y genéricos en Java

| Interfaz | Guarda | Implementación habitual |
|---|---|---|
| `List` | elementos en orden, con repetidos | `ArrayList` |
| `Set` | elementos sin repetir | `HashSet` |
| `Map` | pares de clave y valor | `HashMap` |
| `Deque` | una pila o una cola | `ArrayDeque` |

Entre `< >` va el tipo de los elementos. Tiene que ser una clase: `List<Integer>`, no
`List<int>`.

## List

```java
void main() {
    List<String> tareas = new ArrayList<>();
    tareas.add("leer");
    tareas.add("correr");
    tareas.add("leer");

    IO.println(tareas.get(0)); // leer
    IO.println(tareas.size()); // 3
    tareas.remove("leer"); // quita la primera
    IO.println(tareas); // [correr, leer]
    IO.println(tareas.contains("nadar")); // false
}
```

La variable se declara con la interfaz, `List`, para poder cambiar la implementación.

`List.of` crea una lista que no se puede modificar:

```java
void main() {
    List<String> dias = List.of("lun", "mar");
    try {
        dias.add("mié");
    } catch (UnsupportedOperationException error) {
        IO.println("No se puede modificar"); // No se puede modificar
    }

    var copia = new ArrayList<>(dias);
    copia.add("mié");
    IO.println(copia.size()); // 3
}
```

## Borrar mientras se recorre

Quitar elementos dentro de un *for-each* lanza un `ConcurrentModificationException`.
`removeIf` lo resuelve:

```java
void main() {
    var numeros = new ArrayList<>(List.of(1, 2, 3, 4));
    numeros.removeIf(n -> n % 2 == 0);
    IO.println(numeros); // [1, 3]
}
```

## Set

```java
void main() {
    Set<String> etiquetas = new HashSet<>(List.of("java", "web"));
    IO.println(etiquetas.add("java")); // false
    IO.println(etiquetas.size()); // 2

    var comunes = new TreeSet<>(Set.of(1, 2, 3));
    comunes.retainAll(Set.of(2, 3, 4));
    IO.println(comunes); // [2, 3]
}
```

`HashSet` y `HashMap` no garantizan un orden. `LinkedHashMap` conserva el de llegada y
`TreeMap` mantiene las claves ordenadas; lo mismo vale para los `Set`.

## Map

```java
void main() {
    Map<String, Integer> veces = new TreeMap<>();
    for (String palabra : "pan sal pan".split(" ")) {
        veces.merge(palabra, 1, Integer::sum);
    }

    IO.println(veces); // {pan=2, sal=1}
    IO.println(veces.get("miel")); // null
    IO.println(veces.getOrDefault("miel", 0)); // 0

    for (var entrada : veces.entrySet()) {
        IO.println(entrada.getKey() + " → " + entrada.getValue());
    }
}
```

`merge` guarda 1 si la clave es nueva y, si ya existe, suma. Para agrupar en listas está
`computeIfAbsent`:

```java
void main() {
    Map<Character, List<String>> porInicial = new TreeMap<>();
    for (String nombre : List.of("Ada", "Grace", "Alan")) {
        porInicial.computeIfAbsent(nombre.charAt(0), _ -> new ArrayList<>()).add(nombre);
    }
    IO.println(porInicial); // {A=[Ada, Alan], G=[Grace]}
}
```

Para usar una clase propia como clave, necesita `equals` y `hashCode`. Un
[record](records_y_enums.md) ya los tiene.

## Ordenar

```java
record Persona(String nombre, int edad) {}

void main() {
    var personas = new ArrayList<>(List.of(
        new Persona("Grace", 40), new Persona("Ada", 36), new Persona("Alan", 40)));

    personas.sort(Comparator.comparingInt(Persona::edad).reversed()
        .thenComparing(Persona::nombre));

    for (var persona : personas) {
        IO.print(persona.nombre() + " ");
    }
    IO.println();
}
```

Escribe `Alan Grace Ada`: por edad de mayor a menor y, en caso de empate, por nombre.

## Genéricos propios

`T` es un tipo que se decide al usar la clase.

```java
class Caja<T> {
    private T contenido;

    void guardar(T valor) {
        contenido = valor;
    }

    T sacar() {
        return contenido;
    }
}

<T extends Comparable<T>> T mayor(List<T> lista) {
    T mayor = lista.getFirst();
    for (T elemento : lista) {
        if (elemento.compareTo(mayor) > 0) mayor = elemento;
    }
    return mayor;
}

void main() {
    var caja = new Caja<String>();
    caja.guardar("hola");
    IO.println(caja.sacar().length()); // 4

    IO.println(mayor(List.of(3, 9, 4))); // 9
    IO.println(mayor(List.of("pera", "uva"))); // uva
}
```

`T extends Comparable<T>` exige que los elementos se puedan comparar.

Una `List<Integer>` no es una `List<Number>`. Para aceptar cualquier lista de números
que solo se va a leer, el parámetro se escribe `List<? extends Number>`.

## Practica

1. Quita los repetidos de una lista conservando el orden.
2. Haz una agenda con `Map<String, String>`: añadir, buscar y borrar.
3. Escribe una clase `Pila<T>` con `apilar`, `sacar` y `estaVacia`.

Sigue con [excepciones y archivos](excepciones_y_archivos.md).
