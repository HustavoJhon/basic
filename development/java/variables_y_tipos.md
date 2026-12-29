# Variables y tipos en Java

Cada variable tiene un tipo, que no cambia.

```java
void main() {
    int edad = 36;
    double altura = 1.65;
    boolean activa = true;
    char inicial = 'A';
    String nombre = "Ada";

    var ciudad = "Lima"; // el compilador deduce String
    final int MAXIMO = 100; // no se puede reasignar

    edad = edad + 1;
    IO.println(nombre + " " + edad); // Ada 37
    IO.println(ciudad + " " + altura + " " + activa + " " + inicial + " " + MAXIMO);
}
```

`var` solo vale para variables locales con un valor inicial. Úsalo cuando el tipo se vea
a simple vista.

## Tipos primitivos

| Tipo | Valores |
|---|---|
| `int` | enteros hasta unos 2100 millones; el habitual |
| `long` | enteros más grandes: `10_000_000_000L` |
| `double` | decimales; el habitual |
| `boolean` | `true` o `false` |
| `char` | un carácter, con comillas simples |
| `byte`, `short`, `float` | casos concretos en los que importa el tamaño |

Lo demás son **objetos**: `String`, los arreglos y las clases. Sus variables guardan una
referencia al objeto y pueden valer `null`, que significa «ninguno».

## Números

```java
void main() {
    IO.println(7 / 2); // 3
    IO.println(7 / 2.0); // 3.5
    IO.println(7 % 2); // 1
    IO.println(Math.pow(2, 5)); // 32.0
    IO.println(Math.round(2.6)); // 3

    int maximo = Integer.MAX_VALUE;
    IO.println(maximo + 1); // -2147483648
}
```

- Dos enteros dan una división entera.
- Al pasarse del máximo, el resultado da la vuelta sin avisar. `Math.addExact` lanza un
  error en ese caso.

## Dinero

`double` no representa con exactitud números como 0.1. Para dinero se usa `BigDecimal`,
creado a partir de texto.

```java
void main() {
    IO.println(0.1 + 0.2); // 0.30000000000000004

    var precio = new BigDecimal("0.10");
    var envio = new BigDecimal("0.20");
    IO.println(precio.add(envio)); // 0.30
}
```

## Conversiones

```java
void main() {
    int entero = 5;
    double decimal = entero; // automática: no se pierde nada
    int cortado = (int) 9.99; // explícita: pierde los decimales

    IO.println(decimal); // 5.0
    IO.println(cortado); // 9

    int numero = Integer.parseInt("42");
    String texto = String.valueOf(numero);
    IO.println(numero + 1); // 43
    IO.println(texto + 1); // 421
}
```

`+` con un texto une; por eso `"42" + 1` es `421`. `Integer.parseInt("hola")` lanza un
`NumberFormatException`.

## Comparar

```java
void main() {
    String a = "hola";
    String b = new String("hola");

    IO.println(a == b); // false
    IO.println(a.equals(b)); // true
    IO.println(3 == 3.0); // true
}
```

`==` compara primitivos por su valor. Con objetos pregunta si son **el mismo objeto**.
Para el contenido, siempre `equals`.

## Primitivos y sus clases

Cada primitivo tiene una clase: `int` e `Integer`, `double` y `Double`. Las colecciones
la necesitan, y Java convierte entre ambos solo.

```java
void main() {
    Integer cantidad = 5;
    int doble = cantidad * 2;
    IO.println(doble); // 10

    Integer x = 1000;
    Integer y = 1000;
    IO.println(x.equals(y)); // true
}
```

Un `Integer` puede ser `null`; convertirlo a `int` en ese caso lanza un
`NullPointerException`.

## Practica

1. Convierte 25 °C a Fahrenheit. Fíjate en qué pasa si escribes `9 / 5`.
2. Calcula cuántas horas y minutos son 135 minutos con `/` y `%`.
3. Compara dos textos iguales con `==` y con `equals`.

Sigue con [condicionales y bucles](condicionales_y_bucles.md).
