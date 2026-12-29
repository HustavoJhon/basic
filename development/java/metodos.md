# Métodos en Java

Un método da nombre a un bloque de código. Su firma indica qué devuelve, cómo se llama y
qué recibe.

```java
int sumar(int a, int b) {
    return a + b;
}

void saludar(String nombre) {
    IO.println("Hola, " + nombre);
}

void main() {
    IO.println(sumar(2, 3)); // 5
    saludar("Ada");
}
```

`void` significa que no devuelve nada. Si promete un `int`, todos los caminos deben
llegar a un `return`.

En la forma clásica, los métodos que llama `main` directamente llevan `static`. Se
explica en [clases y objetos](clases_y_objetos.md).

## Salir pronto

Comprobar primero los casos especiales deja el camino normal sin anidar.

```java
double media(int[] notas) {
    if (notas.length == 0) return 0;

    int suma = 0;
    for (int nota : notas) {
        suma += nota;
    }
    return (double) suma / notas.length;
}

void main() {
    IO.println(media(new int[] {7, 8})); // 7.5
    IO.println(media(new int[] {})); // 0.0
}
```

## Sobrecarga

Varios métodos pueden tener el mismo nombre si reciben parámetros distintos. Java no
tiene valores por defecto, y esta es la forma de conseguirlos.

```java
String saludo(String nombre) {
    return saludo(nombre, "Hola");
}

String saludo(String nombre, String formula) {
    return formula + ", " + nombre;
}

void main() {
    IO.println(saludo("Ada")); // Hola, Ada
    IO.println(saludo("Ada", "Buenas")); // Buenas, Ada
}
```

## Cantidad variable de argumentos

```java
int total(int... precios) {
    int suma = 0;
    for (int precio : precios) {
        suma += precio;
    }
    return suma;
}

void main() {
    IO.println(total(10, 20, 5)); // 35
    IO.println(total()); // 0
}
```

Dentro del método, `precios` es un arreglo. Tiene que ser el último parámetro.

## Se pasa siempre una copia

Con un primitivo se copia el valor. Con un objeto se copia la **referencia**: el método
puede modificar el objeto, pero no cambiar a cuál apunta la variable original.

```java
void cambiar(int numero, int[] lista) {
    numero = 99;
    lista[0] = 99;
    lista = new int[] {0}; // solo cambia la copia de la referencia
}

void main() {
    int numero = 1;
    int[] lista = {1, 2};
    cambiar(numero, lista);
    IO.println(numero); // 1
    IO.println(lista[0]); // 99
}
```

## Recursividad

Un método que se llama a sí mismo. Necesita un caso base que lo detenga.

```java
long factorial(int n) {
    if (n <= 1) return 1; // caso base
    return n * factorial(n - 1);
}

void main() {
    IO.println(factorial(5)); // 120
}
```

Sin caso base termina en un `StackOverflowError`.

## Documentar

```java
/**
 * Calcula el precio con impuesto.
 *
 * @param precio importe sin impuesto
 * @param impuesto proporción, por ejemplo 0.18
 * @return el importe final
 */
double conImpuesto(double precio, double impuesto) {
    return precio * (1 + impuesto);
}

void main() {
    IO.println(conImpuesto(100, 0.5)); // 150.0
}
```

El editor muestra este comentario, llamado Javadoc, al usar el método.

## Practica

1. Escribe `esPrimo(int n)`.
2. Escribe `mayor` para dos y para tres números, usando sobrecarga.
3. Escribe `esPalindromo(String texto)` con un bucle.

Sigue con [arreglos y texto](arreglos_y_texto.md).
