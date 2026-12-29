# Primeros pasos con Java

Java se compila a un código intermedio, el **bytecode**, que ejecuta la JVM. El mismo
programa funciona en cualquier sistema que tenga una JVM.

| Sigla | Qué es |
|---|---|
| JVM | la máquina virtual que ejecuta el bytecode |
| JDK | la JVM, el compilador y las herramientas; es lo que se instala |

## Instalar

[Eclipse Temurin](https://adoptium.net) es una distribución gratuita del JDK.

```bash
java --version
javac --version
```

## El primer programa

`Hola.java`:

```java
void main() {
    String nombre = "Ada";
    IO.println("Hola, " + nombre); // Hola, Ada
}
```

```bash
java Hola.java
```

- `void main()` es donde empieza el programa.
- `IO.println` escribe una línea.
- Cada instrucción termina en `;` y los bloques van entre llaves.

## La forma clásica

Hasta Java 24 todo tenía que estar dentro de una clase. Es lo que hay en casi todos los
proyectos y tutoriales:

```java
public class Hola {
    public static void main(String[] args) {
        System.out.println("Hola, Ada");
    }
}
```

| Parte | Significado |
|---|---|
| `public class Hola` | una clase pública; el archivo se debe llamar `Hola.java` |
| `static` | se puede llamar sin crear un objeto |
| `String[] args` | los argumentos de la línea de comandos |

Las dos hacen lo mismo. La forma compacta también importa sola lo más usado, como `List`
o `Map`; en la clásica hay que escribir `import java.util.List;`.

## Compilar

```bash
javac Hola.java      # crea Hola.class, el bytecode
java Hola            # lo ejecuta: sin extensión
```

`java Hola.java` hace los dos pasos en memoria. Es cómodo para aprender y para scripts.

## Leer del teclado

```java
void main() {
    // En un programa real: String texto = IO.readln("¿Tu edad? ");
    String texto = "36";
    int edad = Integer.parseInt(texto);
    IO.println("El año que viene: " + (edad + 1)); // El año que viene: 37
}
```

`readln` siempre devuelve texto. Para calcular hay que convertirlo.

## Proyectos de verdad

Con varias clases y dependencias se usa una herramienta de construcción: **Maven** o
**Gradle**. Ambas esperan esta estructura:

```text
mi-proyecto/
├── pom.xml                # Maven; en Gradle, build.gradle.kts
└── src/
    ├── main/java/         # el código
    └── test/java/         # las pruebas
```

| Maven | Para |
|---|---|
| `mvn compile` | compilar |
| `mvn test` | ejecutar las pruebas |
| `mvn package` | crear el `.jar` |

La carpeta `target/` no se sube a Git.

## Practica

1. Ejecuta el saludo con tu nombre en las dos formas.
2. Quita un `;` y localiza en el error la línea que falla.
3. Pide un número con `IO.readln` y muestra su doble.

Sigue con [variables y tipos](variables_y_tipos.md).
