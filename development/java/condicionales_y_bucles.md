# Condicionales y bucles en Java

## if

```java
void main() {
    int nota = 8;

    if (nota >= 9) {
        IO.println("Sobresaliente");
    } else if (nota >= 6) {
        IO.println("Aprobado"); // Aprobado
    } else {
        IO.println("Suspenso");
    }

    String estado = nota >= 6 ? "pasa" : "repite";
    IO.println(estado); // pasa
}
```

Las condiciones se combinan con `&&` (y), `||` (o) y `!` (no). Si la primera parte ya
decide el resultado, la segunda no se evalúa:

```java
void main() {
    String nombre = null;
    if (nombre != null && nombre.length() > 3) {
        IO.println("Nombre largo");
    } else {
        IO.println("Sin nombre"); // Sin nombre
    }
}
```

## switch

Con flechas devuelve un valor y no necesita `break`.

```java
String tipo(String dia) {
    return switch (dia) {
        case "sábado", "domingo" -> "descanso";
        case "viernes" -> "casi";
        default -> "trabajo";
    };
}

void main() {
    IO.println(tipo("domingo")); // descanso
    IO.println(tipo("lunes")); // trabajo
}
```

En código antiguo verás `case "lunes":` con `break`. Olvidar el `break` hace que siga
con el caso siguiente, un error muy común.

## for

```java
void main() {
    for (int i = 1; i <= 3; i++) {
        IO.print(i + " ");
    }
    IO.println();

    String[] colores = {"rojo", "verde"};
    for (String color : colores) {
        IO.println(color);
    }
}
```

El primero cuenta: inicio, condición y paso. El segundo, *for-each*, recorre cualquier
colección y es el preferible si no necesitas la posición.

## while y do-while

```java
void main() {
    int numero = 1234;
    int suma = 0;
    while (numero > 0) {
        suma += numero % 10; // última cifra
        numero /= 10; // la quita
    }
    IO.println(suma); // 10

    int intentos = 0;
    do {
        intentos++;
    } while (intentos < 3);
    IO.println(intentos); // 3
}
```

`do-while` ejecuta el bloque al menos una vez: encaja al pedir un dato hasta que sea
válido.

## break y continue

```java
void main() {
    for (int i = 1; i <= 10; i++) {
        if (i % 2 == 0) continue; // salta los pares
        if (i > 7) break; // termina el bucle
        IO.print(i + " ");
    }
    IO.println();
}
```

Escribe `1 3 5 7`.

## Errores frecuentes

| Error | Consecuencia |
|---|---|
| `i <= lista.length` | se sale por una posición; es `<` |
| `if (x = 5)` | no compila: `=` asigna, `==` compara |
| `;` después del `for (...)` | el bloque se ejecuta una sola vez |
| no cambiar la variable del `while` | bucle infinito; se corta con `Ctrl+C` |

## Practica

1. Escribe FizzBuzz del 1 al 20.
2. Muestra la tabla de multiplicar de un número.
3. Escribe un `switch` que dé los días de cada mes, sin contar los bisiestos.

Sigue con [métodos](metodos.md).
