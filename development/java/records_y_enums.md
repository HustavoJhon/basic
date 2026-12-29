# Records y enums en Java

## Records

Una clase para guardar datos que no cambian, en una línea. Java escribe el constructor,
los métodos para leer, `equals`, `hashCode` y `toString`.

```java
record Punto(int x, int y) {}

void main() {
    var punto = new Punto(3, 4);
    IO.println(punto.x()); // 3
    IO.println(punto); // Punto[x=3, y=4]
    IO.println(punto.equals(new Punto(3, 4))); // true
}
```

Se lee con `punto.x()`, sin `get`. No hay forma de modificarlo: se crea otro.

## Validar y añadir métodos

```java
record Producto(String nombre, double precio) {
    Producto {
        if (nombre.isBlank()) throw new IllegalArgumentException("Falta el nombre");
        if (precio < 0) throw new IllegalArgumentException("Precio negativo");
    }

    Producto conDescuento(double proporcion) {
        return new Producto(nombre, precio * (1 - proporcion));
    }

    static Producto gratis(String nombre) {
        return new Producto(nombre, 0);
    }
}

void main() {
    var libro = new Producto("Libro", 20);
    IO.println(libro.conDescuento(0.5)); // Producto[nombre=Libro, precio=10.0]
    IO.println(libro.precio()); // 20.0
    IO.println(Producto.gratis("Folleto").precio()); // 0.0
}
```

El constructor sin paréntesis solo comprueba; la asignación se hace sola.

Si un campo es una lista, el record no impide modificarla. Guarda una copia:
`etiquetas = List.copyOf(etiquetas);`.

## Enums

Un conjunto cerrado de valores. Evita textos sueltos que se pueden escribir mal.

```java
enum Estado {
    PENDIENTE, EN_CURSO, HECHA
}

String icono(Estado estado) {
    return switch (estado) {
        case PENDIENTE -> "[ ]";
        case EN_CURSO -> "[~]";
        case HECHA -> "[x]";
    };
}

void main() {
    IO.println(icono(Estado.HECHA)); // [x]
    IO.println(Estado.valueOf("PENDIENTE")); // PENDIENTE
    IO.println(Estado.values().length); // 3
}
```

El `switch` cubre todos los valores, así que no necesita `default`. Si añades un estado,
deja de compilar hasta que lo trates. Los enums se comparan con `==`.

Cada valor puede llevar datos y métodos:

```java
enum Planeta {
    TIERRA(9.8), MARTE(3.7);

    private final double gravedad;

    Planeta(double gravedad) {
        this.gravedad = gravedad;
    }

    double peso(double masa) {
        return masa * gravedad;
    }
}

void main() {
    IO.println(Planeta.MARTE.peso(10)); // 37.0
    IO.println(Planeta.TIERRA.name()); // TIERRA
}
```

## Interfaces selladas

`sealed` limita quién puede implementar una interfaz. Con records, sirve para modelar
«una de estas formas, cada una con sus datos».

```java
sealed interface Pago permits Efectivo, Tarjeta, Transferencia {}

record Efectivo(double entregado) implements Pago {}

record Tarjeta(String numero, int cuotas) implements Pago {}

record Transferencia(String cuenta) implements Pago {}

String describir(Pago pago) {
    return switch (pago) {
        case Efectivo e -> "Efectivo: " + e.entregado();
        case Tarjeta(String numero, int cuotas) when cuotas > 1 ->
            numero + " en " + cuotas + " cuotas";
        case Tarjeta(String numero, _) -> numero + " al contado";
        case Transferencia t -> "Transferencia desde " + t.cuenta();
    };
}

void main() {
    IO.println(describir(new Efectivo(50))); // Efectivo: 50.0
    IO.println(describir(new Tarjeta("*1234", 3))); // *1234 en 3 cuotas
    IO.println(describir(new Tarjeta("*1234", 1))); // *1234 al contado
    IO.println(describir(new Transferencia("ES-01"))); // Transferencia desde ES-01
}
```

- `case Tarjeta(String numero, int cuotas)` abre el record y saca sus datos.
- `when` añade una condición; ese caso va antes que el general.
- `_` marca un dato que no se usa.

El compilador comprueba que no falta ningún tipo de pago.

## Cuál usar

| Necesitas | Usa |
|---|---|
| datos que no cambian | `record` |
| una lista fija de opciones | `enum` |
| opciones con datos distintos | `sealed interface` y records |
| estado que cambia con reglas | `class` |

## Practica

1. Crea `Dinero(BigDecimal cantidad, String moneda)` con un método `sumar` que rechace
   monedas distintas.
2. Crea `Semaforo` con un método `siguiente`.
3. Añade `Cripto` a `Pago` y observa qué deja de compilar.

Sigue con [colecciones y genéricos](colecciones_y_genericos.md).
