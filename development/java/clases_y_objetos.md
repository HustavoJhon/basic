# Clases y objetos en Java

Una clase es el molde; un objeto, cada pieza hecha con él. Reúne datos (campos) y lo que
se puede hacer con ellos (métodos).

```java
class Cuenta {
    private final String titular;
    private double saldo;

    Cuenta(String titular) {
        this.titular = titular;
    }

    void ingresar(double cantidad) {
        if (cantidad <= 0) {
            throw new IllegalArgumentException("La cantidad debe ser positiva");
        }
        saldo += cantidad;
    }

    double getSaldo() {
        return saldo;
    }

    String getTitular() {
        return titular;
    }
}

void main() {
    var cuenta = new Cuenta("Ada");
    cuenta.ingresar(50);
    IO.println(cuenta.getTitular() + ": " + cuenta.getSaldo()); // Ada: 50.0
}
```

- El **constructor** se llama como la clase y prepara el objeto.
- `this.titular` es el campo; `titular`, el parámetro.
- Un campo `final` se asigna una sola vez.
- Los campos sin valor empiezan en `0`, `false` o `null`.

## Encapsulación

Con `saldo` privado, la única forma de cambiarlo es `ingresar`, que comprueba la
cantidad. El objeto nunca queda en un estado inválido.

| Modificador | Se accede desde |
|---|---|
| `private` | la propia clase |
| ninguno | el mismo paquete |
| `protected` | el paquete y las subclases |
| `public` | cualquier sitio |

Empieza por `private` y abre solo lo necesario. Un *setter* para cada campo anula la
ventaja: mejor métodos que digan qué ocurre, como `ingresar`.

## Varios constructores

```java
class Rectangulo {
    private final double ancho;
    private final double alto;

    Rectangulo(double ancho, double alto) {
        this.ancho = ancho;
        this.alto = alto;
    }

    Rectangulo(double lado) {
        this(lado, lado); // llama al otro
    }

    double area() {
        return ancho * alto;
    }
}

void main() {
    IO.println(new Rectangulo(3, 4).area()); // 12.0
    IO.println(new Rectangulo(5).area()); // 25.0
}
```

## static

Pertenece a la clase y no a cada objeto. Se usa con el nombre de la clase.

```java
class Ticket {
    static final String PREFIJO = "T-";
    private static int creados = 0;

    private final int numero;

    Ticket() {
        creados++;
        numero = creados;
    }

    String codigo() {
        return PREFIJO + numero;
    }

    static int total() {
        return creados;
    }
}

void main() {
    new Ticket();
    IO.println(new Ticket().codigo()); // T-2
    IO.println(Ticket.total()); // 2
}
```

Un método `static` no tiene `this`. Por eso en la forma clásica `main`, que es `static`,
solo puede llamar directamente a otros métodos `static`.

## toString, equals y hashCode

Todas las clases los heredan. Sin escribirlos, `toString` da algo como `Punto@1b6d` y
`equals` solo es cierto para el mismo objeto.

```java
class Punto {
    private final int x;
    private final int y;

    Punto(int x, int y) {
        this.x = x;
        this.y = y;
    }

    @Override
    public String toString() {
        return "(" + x + ", " + y + ")";
    }

    @Override
    public boolean equals(Object otro) {
        return otro instanceof Punto p && x == p.x && y == p.y;
    }

    @Override
    public int hashCode() {
        return Objects.hash(x, y);
    }
}

void main() {
    IO.println(new Punto(1, 2)); // (1, 2)
    IO.println(new Punto(1, 2).equals(new Punto(1, 2))); // true
}
```

`equals` y `hashCode` van siempre juntos: `HashMap` y `HashSet` usan los dos. Si la clase
solo guarda datos, un [record](records_y_enums.md) los escribe por ti.

## Paquetes

Agrupan clases y coinciden con las carpetas. `package com.ejemplo.banco;` va en la
primera línea de un archivo dentro de `com/ejemplo/banco/`, y desde otro paquete se usa
con `import com.ejemplo.banco.Cuenta;`.

## Practica

1. Añade `retirar` a `Cuenta` y rechaza dejar el saldo en negativo.
2. Crea `Libro` con título, autor y un método `prestar` que falle si ya está prestado.
3. Crea dos cuentas y un método `transferir` entre ellas.

Sigue con [herencia e interfaces](herencia_e_interfaces.md).
