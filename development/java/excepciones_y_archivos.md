# Excepciones y archivos en Java

Una excepción interrumpe el programa hasta que alguien la captura. Si nadie lo hace, el
programa termina y muestra dónde ocurrió.

```java
void main() {
    try {
        int numero = Integer.parseInt("abc");
        IO.println(numero);
    } catch (NumberFormatException error) {
        IO.println("No es un número"); // No es un número
    } finally {
        IO.println("Siempre se ejecuta"); // Siempre se ejecuta
    }
}
```

Captura el tipo más concreto posible. `catch (Exception e)` también atrapa errores de
programación que deberían verse, y un `catch` vacío los esconde.

Si dos fallos se tratan igual: `catch (IOException | DateTimeException error)`.

## Comprobadas y no comprobadas

| | Comprobadas | No comprobadas |
|---|---|---|
| Heredan de | `Exception` | `RuntimeException` |
| El compilador obliga a tratarlas | sí | no |
| Indican | fallos externos que se pueden prever | errores de programación |
| Ejemplos | `IOException`, `SQLException` | `NullPointerException`, `IllegalArgumentException` |

Con una comprobada hay dos opciones: capturarla o declarar con `throws` que el método
puede lanzarla y dejar que decida quien lo llama.

```java
String leer(Path ruta) throws IOException {
    return Files.readString(ruta);
}

void main() {
    try {
        IO.println(leer(Path.of("no-existe.txt")));
    } catch (NoSuchFileException error) {
        IO.println("No existe: " + error.getFile()); // No existe: no-existe.txt
    } catch (IOException error) {
        IO.println("No se pudo leer");
    }
}
```

Los `catch` van del más concreto al más general.

## Lanzar

```java
class SaldoInsuficiente extends RuntimeException {
    private final double faltan;

    SaldoInsuficiente(double faltan) {
        super("Faltan " + faltan);
        this.faltan = faltan;
    }

    double getFaltan() {
        return faltan;
    }
}

double pagar(double saldo, double precio) {
    if (precio < 0) throw new IllegalArgumentException("Precio negativo");
    if (precio > saldo) throw new SaldoInsuficiente(precio - saldo);
    return saldo - precio;
}

void main() {
    IO.println(pagar(50, 20)); // 30.0
    try {
        pagar(10, 25);
    } catch (SaldoInsuficiente error) {
        IO.println(error.getMessage()); // Faltan 15.0
        IO.println(error.getFaltan()); // 15.0
    }
}
```

Al envolver un error en otro, pasa el original como causa,
`new RuntimeException("No se guardó", error)`, para no perder dónde empezó.

## Archivos

`Path` es una ruta y `Files` tiene las operaciones.

```java
void main() throws IOException {
    Path ruta = Files.createTempFile("notas", ".txt");

    Files.writeString(ruta, "uno\ndos\n");
    Files.writeString(ruta, "tres\n", StandardOpenOption.APPEND);

    List<String> lineas = Files.readAllLines(ruta);
    IO.println(lineas); // [uno, dos, tres]
    IO.println(Files.exists(ruta)); // true

    Files.delete(ruta);
    IO.println(Files.exists(ruta)); // false
}
```

`readString` y `readAllLines` cargan todo en memoria: van bien con archivos pequeños.

## try con recursos

Lo que se abre se tiene que cerrar, también si algo falla. Declarado entre paréntesis,
Java lo cierra solo.

```java
void main() throws IOException {
    Path ruta = Files.createTempFile("datos", ".txt");
    Files.writeString(ruta, "10\n20\nx\n30\n");

    int suma = 0;
    try (BufferedReader lector = Files.newBufferedReader(ruta)) {
        String linea;
        while ((linea = lector.readLine()) != null) {
            try {
                suma += Integer.parseInt(linea);
            } catch (NumberFormatException error) {
                IO.println("Se ignora: " + linea); // Se ignora: x
            }
        }
    }
    IO.println(suma); // 60
    Files.delete(ruta);
}
```

Funciona con cualquier clase que implemente `AutoCloseable`: archivos, conexiones a
bases de datos o ejecutores. Lee línea a línea, así que sirve para archivos enormes.

## Leer una traza

```text
Exception in thread "main" java.lang.NumberFormatException: For input string: "abc"
    at java.base/java.lang.Integer.parseInt(Integer.java:661)
    at Tienda.leerPrecio(Tienda.java:24)
    at Tienda.main(Tienda.java:8)
```

Se lee el mensaje y luego se busca la primera línea de **tu** código: aquí,
`Tienda.java:24`. Si hay un `Caused by`, el origen es el último.

## Practica

1. Escribe `leerEntero(String texto, int porDefecto)` que nunca falle.
2. Lee un archivo CSV de `nombre,precio` y muestra el total, ignorando las líneas malas.
3. Crea la excepción `StockAgotado` y úsala en un método `vender`.

Sigue con [streams y lambdas](streams_y_lambdas.md).
