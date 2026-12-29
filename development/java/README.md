# Java

Lenguaje orientado a objetos y con tipos estáticos. Se ejecuta sobre la JVM y se usa en
servicios de empresa, Android y procesamiento de datos.

## Orden de lectura

1. [Primeros pasos](primeros_pasos.md): el JDK, la JVM y el primer programa.
2. [Variables y tipos](variables_y_tipos.md): primitivos, texto, `var` y conversiones.
3. [Condicionales y bucles](condicionales_y_bucles.md): `if`, `switch`, `for` y `while`.
4. [Métodos](metodos.md): parámetros, sobrecarga y recursividad.
5. [Arreglos y texto](arreglos_y_texto.md): `int[]`, `String` y `StringBuilder`.
6. [Clases y objetos](clases_y_objetos.md): constructores, encapsulación y `static`.
7. [Herencia e interfaces](herencia_e_interfaces.md): `extends`, `implements` y contratos.
8. [Records y enums](records_y_enums.md): datos inmutables y patrones en `switch`.
9. [Colecciones y genéricos](colecciones_y_genericos.md): `List`, `Map` y `Set`.
10. [Excepciones y archivos](excepciones_y_archivos.md): `try`, `throws` y recursos.
11. [Streams y lambdas](streams_y_lambdas.md): procesar colecciones y `Optional`.
12. [Concurrencia](concurrencia.md): hilos virtuales, ejecutores y datos compartidos.

## Cómo probar los ejemplos

Usan **Java 25**, la versión con soporte a largo plazo. Cada bloque es un archivo
completo que se ejecuta sin compilar antes:

```bash
java Ejemplo.java
```

Se escriben en forma compacta, con `void main()` e `IO.println`. En proyectos y en
versiones anteriores verás la forma clásica, con `public class` y
`System.out.println`. Las dos se comparan en [primeros pasos](primeros_pasos.md).

## Para ampliar

- [dev.java](https://dev.java/learn/), los tutoriales oficiales.
- [Documentación de la API](https://docs.oracle.com/en/java/javase/25/docs/api/).
