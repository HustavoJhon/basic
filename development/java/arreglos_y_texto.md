# Arreglos y texto en Java

## Arreglos

Tienen un tamaño fijo y un solo tipo. Se cuenta desde 0.

```java
void main() {
    int[] notas = {7, 9, 5};
    String[] nombres = new String[2]; // dos posiciones con null

    nombres[0] = "Ada";
    notas[1] = 10;

    IO.println(notas.length); // 3
    IO.println(notas[notas.length - 1]); // 5
    IO.println(nombres[1]); // null
    IO.println(Arrays.toString(notas)); // [7, 10, 5]
}
```

Leer `notas[3]` lanza un `ArrayIndexOutOfBoundsException`. Mostrar un arreglo sin
`Arrays.toString` da algo como `[I@1b6d3586`.

## La clase Arrays

```java
void main() {
    int[] numeros = {5, 2, 8};
    int[] copia = Arrays.copyOf(numeros, numeros.length);
    Arrays.sort(numeros);

    IO.println(Arrays.toString(numeros)); // [2, 5, 8]
    IO.println(Arrays.toString(copia)); // [5, 2, 8]
    IO.println(Arrays.equals(numeros, copia)); // false
    IO.println(Arrays.stream(numeros).sum()); // 15
}
```

`int[] otro = numeros` no copia: las dos variables apuntan al mismo arreglo.

## Dos dimensiones

```java
void main() {
    int[][] tablero = {
        {1, 2, 3},
        {4, 5, 6},
    };
    IO.println(tablero[1][2]); // 6

    for (int[] fila : tablero) {
        IO.println(Arrays.toString(fila));
    }
}
```

Si la lista tiene que crecer, usa `ArrayList`, en
[colecciones y genéricos](colecciones_y_genericos.md).

## String

Un texto no se puede modificar: cada método devuelve uno nuevo.

```java
void main() {
    String frase = "  Hola, Mundo ";
    frase.trim(); // no sirve de nada: se pierde el resultado
    String limpia = frase.strip();

    IO.println(limpia); // Hola, Mundo
    IO.println(limpia.toUpperCase()); // HOLA, MUNDO
    IO.println(limpia.substring(0, 4)); // Hola
    IO.println(limpia.charAt(0)); // H
    IO.println(limpia.replace("Mundo", "Ada")); // Hola, Ada
}
```

| Método | Resultado |
|---|---|
| `length()` | cantidad de caracteres |
| `isBlank()` | si está vacío o solo tiene espacios |
| `contains("x")` | si aparece |
| `indexOf("x")` | posición, o `-1` |
| `startsWith()`, `endsWith()` | si empieza o termina así |
| `equalsIgnoreCase()` | comparar sin distinguir mayúsculas |
| `split(",")` | separar en un arreglo |
| `String.join("-", partes)` | unir |
| `repeat(3)` | repetir |

## Dar formato

```java
void main() {
    String linea = "%s tiene %d años y mide %.2f".formatted("Ada", 36, 1.653);
    IO.println(linea.replace(',', '.')); // Ada tiene 36 años y mide 1.65

    String json = """
        {
          "nombre": "Ada"
        }
        """;
    IO.print(json);
}
```

`%s` es texto, `%d` un entero y `%.2f` un decimal con dos cifras; el separador decimal
depende del idioma del sistema, y por eso el ejemplo cambia la coma. Las tres comillas
crean un bloque de varias líneas y quitan la sangría común.

## StringBuilder

Unir textos con `+` dentro de un bucle crea uno nuevo en cada vuelta. `StringBuilder`
trabaja siempre sobre el mismo.

```java
void main() {
    var texto = new StringBuilder();
    for (int i = 1; i <= 5; i++) {
        texto.append(i).append(' ');
    }
    IO.println(texto.toString().strip()); // 1 2 3 4 5
    IO.println(new StringBuilder("hola").reverse()); // aloh
}
```

## Practica

1. Encuentra el mayor y el menor de un arreglo sin ordenarlo.
2. Cuenta las vocales de una frase.
3. Convierte `"ada lovelace"` en `"Ada Lovelace"`.

Sigue con [clases y objetos](clases_y_objetos.md).
