//! Ejercicios de Java.
//!
//! La explicación de cada tema está en los documentos del vault: aquí solo
//! hay práctica. La ruta de aprendizaje enlaza cada ejercicio con su lección.

use crate::code_lab::catalog::{CatalogSeed, ExerciseSeed, LanguageSeed, PathSeed, case, example};
use crate::code_lab::domain::Difficulty;

const PATH: &str = "java-practica";

const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-saludo",
        title: "Saludo con nombre",
        difficulty: Difficulty::Easy,
        topic: "primeros pasos",
        level: 1,
        concepts: &["IO.readln", "IO.println"],
        description_md: "Lee un nombre e imprime `Hola, NOMBRE`.",
        examples: &[example("Ada", "Hola, Ada")],
        constraints: &[],
        hints: &[
            "`IO.readln()` lee una línea y la devuelve como texto.",
            "El signo `+` une textos.",
        ],
        starter_code: "void main() {\n    String nombre = IO.readln();\n\n    // TODO: imprime el saludo.\n}\n",
        reference_solution: r#"void main() {
    String nombre = IO.readln();

    IO.println("Hola, " + nombre);
}
"#,
        test_cases: &[
            case("ejemplo", "Ada\n", "Hola, Ada\n", true),
            case("compuesto", "Ana María\n", "Hola, Ana María\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-forma-clasica",
        title: "La forma clásica",
        difficulty: Difficulty::Medium,
        topic: "primeros pasos",
        level: 2,
        concepts: &["class", "static", "System.out"],
        description_md: "Escribe el programa en la forma clásica, con la clase `Main` y su método `main`. Lee dos números, uno por línea, e imprime su suma.",
        examples: &[example("2\n3", "5")],
        constraints: &["Usa `public class Main` y `System.out.println`."],
        hints: &[
            "La firma es `public static void main(String[] args)`.",
            "`Scanner` hay que importarlo: `import java.util.Scanner;`.",
        ],
        starter_code: r#"import java.util.Scanner;

public class Main {
    public static void main(String[] args) {
        Scanner lector = new Scanner(System.in);
        // TODO: lee dos enteros e imprime la suma.
    }
}
"#,
        reference_solution: r#"import java.util.Scanner;

public class Main {
    public static void main(String[] args) {
        Scanner lector = new Scanner(System.in);
        int a = lector.nextInt();
        int b = lector.nextInt();
        System.out.println(a + b);
    }
}
"#,
        test_cases: &[
            case("ejemplo", "2\n3\n", "5\n", true),
            case("negativo", "-7\n4\n", "-3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-media",
        title: "Media con decimales",
        difficulty: Difficulty::Easy,
        topic: "variables y tipos",
        level: 1,
        concepts: &["int", "double", "conversión"],
        description_md: "Lee dos notas enteras, una por línea, e imprime su media con decimales. La media de 7 y 8 es `7.5`, no `7`.",
        examples: &[example("7\n8", "7.5")],
        constraints: &[],
        hints: &[
            "Dos enteros dan una división entera.",
            "Basta con que uno sea decimal: `/ 2.0`.",
        ],
        starter_code: r#"void main() {
    int a = Integer.parseInt(IO.readln());
    int b = Integer.parseInt(IO.readln());

    // TODO: no pierdas los decimales.
    double media = (a + b) / 2;
    IO.println(media);
}
"#,
        reference_solution: r#"void main() {
    int a = Integer.parseInt(IO.readln());
    int b = Integer.parseInt(IO.readln());

    double media = (a + b) / 2.0;
    IO.println(media);
}
"#,
        test_cases: &[
            case("ejemplo", "7\n8\n", "7.5\n", true),
            case("exacta", "6\n8\n", "7.0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-minutos",
        title: "Horas y minutos",
        difficulty: Difficulty::Easy,
        topic: "variables y tipos",
        level: 1,
        concepts: &["/", "%"],
        description_md: "Lee una cantidad de minutos e imprímela como `H h M min`.",
        examples: &[example("135", "2 h 15 min")],
        constraints: &[],
        hints: &["`/` da las horas completas y `%`, los minutos que sobran."],
        starter_code: r#"void main() {
    int total = Integer.parseInt(IO.readln());

    // TODO: calcula las horas y los minutos.
    int horas = 0;
    int minutos = total;
    IO.println(horas + " h " + minutos + " min");
}
"#,
        reference_solution: r#"void main() {
    int total = Integer.parseInt(IO.readln());

    int horas = total / 60;
    int minutos = total % 60;
    IO.println(horas + " h " + minutos + " min");
}
"#,
        test_cases: &[
            case("ejemplo", "135\n", "2 h 15 min\n", true),
            case("menos", "45\n", "0 h 45 min\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-factura",
        title: "Dinero exacto",
        difficulty: Difficulty::Medium,
        topic: "variables y tipos",
        level: 2,
        concepts: &["BigDecimal", "equals"],
        description_md: "Suma los precios, separados por espacios, sin errores de redondeo. Imprime el total con dos decimales.",
        examples: &[example("0.10 0.20", "0.30")],
        constraints: &[],
        hints: &[
            "`0.1 + 0.2` con `double` no da `0.3`.",
            "Crea cada `BigDecimal` a partir del texto. No cambia al sumar: guarda lo que devuelve `add`.",
        ],
        starter_code: r#"void main() {
    // TODO: usa BigDecimal.
    double total = 0;
    for (String precio : IO.readln().split(" ")) {
        total += Double.parseDouble(precio);
    }
    IO.println(total);
}
"#,
        reference_solution: r#"void main() {
    BigDecimal total = BigDecimal.ZERO;
    for (String precio : IO.readln().split(" ")) {
        total = total.add(new BigDecimal(precio));
    }
    IO.println(total.setScale(2, RoundingMode.HALF_UP));
}
"#,
        test_cases: &[
            case("ejemplo", "0.10 0.20\n", "0.30\n", true),
            case("varios", "19.99 5 0.01\n", "25.00\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-calificacion",
        title: "Calificación",
        difficulty: Difficulty::Easy,
        topic: "condicionales",
        level: 1,
        concepts: &["if", "else if"],
        description_md: "Según la nota, imprime `sobresaliente` (9 o más), `aprobado` (6 o más) o `suspenso`.",
        examples: &[example("9", "sobresaliente")],
        constraints: &[],
        hints: &["Empieza por la condición más exigente."],
        starter_code: r#"void main() {
    int nota = Integer.parseInt(IO.readln());

    // TODO: elige el texto según la nota.
    IO.println("aprobado");
}
"#,
        reference_solution: r#"void main() {
    int nota = Integer.parseInt(IO.readln());

    if (nota >= 9) {
        IO.println("sobresaliente");
    } else if (nota >= 6) {
        IO.println("aprobado");
    } else {
        IO.println("suspenso");
    }
}
"#,
        test_cases: &[
            case("ejemplo", "9\n", "sobresaliente\n", true),
            case("aprobado", "6\n", "aprobado\n", false),
            case("suspenso", "5\n", "suspenso\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-dias-del-mes",
        title: "Días de cada mes",
        difficulty: Difficulty::Easy,
        topic: "condicionales",
        level: 1,
        concepts: &["switch", "->"],
        description_md: "Lee el número de un mes e imprime cuántos días tiene, sin contar los años bisiestos. Si no existe, imprime `0`.",
        examples: &[example("2", "28")],
        constraints: &[],
        hints: &[
            "Varios valores comparten caso: `case 4, 6, 9, 11 -> 30;`.",
            "`default` recoge lo que no encaja.",
        ],
        starter_code: r#"int dias(int mes) {
    return switch (mes) {
        // TODO: añade los casos.
        default -> 0;
    };
}

void main() {
    IO.println(dias(Integer.parseInt(IO.readln())));
}
"#,
        reference_solution: r#"int dias(int mes) {
    return switch (mes) {
        case 2 -> 28;
        case 4, 6, 9, 11 -> 30;
        case 1, 3, 5, 7, 8, 10, 12 -> 31;
        default -> 0;
    };
}

void main() {
    IO.println(dias(Integer.parseInt(IO.readln())));
}
"#,
        test_cases: &[
            case("ejemplo", "2\n", "28\n", true),
            case("abril", "4\n", "30\n", false),
            case("diciembre", "12\n", "31\n", false),
            case("no-existe", "13\n", "0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-suma-de-cifras",
        title: "Suma de cifras",
        difficulty: Difficulty::Medium,
        topic: "bucles",
        level: 2,
        concepts: &["while", "%", "/"],
        description_md: "Lee un número e imprime la suma de sus cifras.",
        examples: &[example("1234", "10")],
        constraints: &[],
        hints: &[
            "`numero % 10` es la última cifra.",
            "`numero / 10` la quita. Repite mientras quede algo.",
        ],
        starter_code: r#"void main() {
    int numero = Integer.parseInt(IO.readln());
    int suma = 0;

    // TODO: recorre las cifras.
    IO.println(suma);
}
"#,
        reference_solution: r#"void main() {
    int numero = Integer.parseInt(IO.readln());
    int suma = 0;

    while (numero > 0) {
        suma += numero % 10;
        numero /= 10;
    }
    IO.println(suma);
}
"#,
        test_cases: &[
            case("ejemplo", "1234\n", "10\n", true),
            case("cero", "0\n", "0\n", false),
            case("nueves", "9099\n", "27\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-es-par",
        title: "Un método propio",
        difficulty: Difficulty::Easy,
        topic: "métodos",
        level: 1,
        concepts: &["parámetros", "return", "boolean"],
        description_md: "Escribe `esPar`, que devuelve si un número es par. El programa lo usa con cada número de la línea.",
        examples: &[example("4 7", "4 par\n7 impar")],
        constraints: &[],
        hints: &["Una comparación ya es un `boolean`: puedes devolverla directamente."],
        starter_code: r#"boolean esPar(int numero) {
    // TODO
    return false;
}

void main() {
    for (String texto : IO.readln().split(" ")) {
        IO.println(texto + " " + (esPar(Integer.parseInt(texto)) ? "par" : "impar"));
    }
}
"#,
        reference_solution: r#"boolean esPar(int numero) {
    return numero % 2 == 0;
}

void main() {
    for (String texto : IO.readln().split(" ")) {
        IO.println(texto + " " + (esPar(Integer.parseInt(texto)) ? "par" : "impar"));
    }
}
"#,
        test_cases: &[
            case("ejemplo", "4 7\n", "4 par\n7 impar\n", true),
            case("negativos", "0 -3 -8\n", "0 par\n-3 impar\n-8 par\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-sobrecarga",
        title: "Sobrecarga",
        difficulty: Difficulty::Medium,
        topic: "métodos",
        level: 2,
        concepts: &["sobrecarga", "llamada entre métodos"],
        description_md: "Añade una versión de `saludo` con un solo parámetro, que use la fórmula `Hola`. Una línea puede traer `NOMBRE` o `NOMBRE,FÓRMULA`.",
        examples: &[example("Ada\nAlan,Buenas", "Hola, Ada\nBuenas, Alan")],
        constraints: &[],
        hints: &[
            "Dos métodos pueden compartir nombre si sus parámetros son distintos.",
            "La versión corta puede llamar a la larga.",
        ],
        starter_code: r#"String saludo(String nombre, String formula) {
    return formula + ", " + nombre;
}

// TODO: haz que esta versión use la otra.
String saludo(String nombre) {
    return nombre;
}

void main() {
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(",");
        IO.println(partes.length == 2 ? saludo(partes[0], partes[1]) : saludo(partes[0]));
    }
}
"#,
        reference_solution: r#"String saludo(String nombre, String formula) {
    return formula + ", " + nombre;
}

String saludo(String nombre) {
    return saludo(nombre, "Hola");
}

void main() {
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(",");
        IO.println(partes.length == 2 ? saludo(partes[0], partes[1]) : saludo(partes[0]));
    }
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "Ada\nAlan,Buenas\n",
                "Hola, Ada\nBuenas, Alan\n",
                true,
            ),
            case("una", "Grace\n", "Hola, Grace\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-mcd",
        title: "Máximo común divisor",
        difficulty: Difficulty::Hard,
        topic: "métodos",
        level: 3,
        concepts: &["recursividad", "caso base"],
        description_md: "Escribe `mcd` de forma recursiva. Lee dos números e imprime su máximo común divisor.",
        examples: &[example("12 18", "6")],
        constraints: &[],
        hints: &[
            "El mcd de `a` y `b` es el mismo que el de `b` y `a % b`.",
            "El caso base es `b == 0`: el resultado es `a`.",
        ],
        starter_code: r#"int mcd(int a, int b) {
    // TODO: caso base y llamada recursiva.
    return 1;
}

void main() {
    String[] partes = IO.readln().split(" ");
    IO.println(mcd(Integer.parseInt(partes[0]), Integer.parseInt(partes[1])));
}
"#,
        reference_solution: r#"int mcd(int a, int b) {
    if (b == 0) return a;
    return mcd(b, a % b);
}

void main() {
    String[] partes = IO.readln().split(" ");
    IO.println(mcd(Integer.parseInt(partes[0]), Integer.parseInt(partes[1])));
}
"#,
        test_cases: &[
            case("ejemplo", "12 18\n", "6\n", true),
            case("primos", "7 13\n", "1\n", false),
            case("multiplo", "100 25\n", "25\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-mayor",
        title: "El mayor de la lista",
        difficulty: Difficulty::Easy,
        topic: "arreglos",
        level: 1,
        concepts: &["int[]", "for-each"],
        description_md: "Lee números separados por espacios e imprime el mayor, sin ordenar.",
        examples: &[example("3 9 4", "9")],
        constraints: &[],
        hints: &["Empieza con el primero, no con 0: todos podrían ser negativos."],
        starter_code: r#"void main() {
    String[] textos = IO.readln().split(" ");
    int[] numeros = new int[textos.length];
    for (int i = 0; i < textos.length; i++) {
        numeros[i] = Integer.parseInt(textos[i]);
    }

    // TODO: busca el mayor.
    int mayor = 0;
    IO.println(mayor);
}
"#,
        reference_solution: r#"void main() {
    String[] textos = IO.readln().split(" ");
    int[] numeros = new int[textos.length];
    for (int i = 0; i < textos.length; i++) {
        numeros[i] = Integer.parseInt(textos[i]);
    }

    int mayor = numeros[0];
    for (int numero : numeros) {
        if (numero > mayor) mayor = numero;
    }
    IO.println(mayor);
}
"#,
        test_cases: &[
            case("ejemplo", "3 9 4\n", "9\n", true),
            case("negativos", "-5 -2 -9\n", "-2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-capitalizar",
        title: "Nombre con mayúsculas",
        difficulty: Difficulty::Medium,
        topic: "texto",
        level: 2,
        concepts: &["split", "substring", "StringBuilder"],
        description_md: "Convierte cada palabra para que empiece por mayúscula y siga en minúsculas.",
        examples: &[example("ada LOVELACE", "Ada Lovelace")],
        constraints: &[],
        hints: &[
            "`substring(0, 1)` es la primera letra y `substring(1)`, el resto.",
            "Un `StringBuilder` va reuniendo las partes.",
        ],
        starter_code: r#"String capitalizar(String palabra) {
    // TODO
    return palabra;
}

void main() {
    var resultado = new StringBuilder();
    for (String palabra : IO.readln().split(" ")) {
        if (!resultado.isEmpty()) resultado.append(' ');
        resultado.append(capitalizar(palabra));
    }
    IO.println(resultado);
}
"#,
        reference_solution: r#"String capitalizar(String palabra) {
    return palabra.substring(0, 1).toUpperCase() + palabra.substring(1).toLowerCase();
}

void main() {
    var resultado = new StringBuilder();
    for (String palabra : IO.readln().split(" ")) {
        if (!resultado.isEmpty()) resultado.append(' ');
        resultado.append(capitalizar(palabra));
    }
    IO.println(resultado);
}
"#,
        test_cases: &[
            case("ejemplo", "ada LOVELACE\n", "Ada Lovelace\n", true),
            case("letra", "y él\n", "Y Él\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-rectangulo",
        title: "Tu primera clase",
        difficulty: Difficulty::Easy,
        topic: "clases",
        level: 1,
        concepts: &["constructor", "this", "private"],
        description_md: "Completa el constructor y `area`. El programa crea un rectángulo e imprime su área.",
        examples: &[example("3 4", "12")],
        constraints: &[],
        hints: &["`this.ancho` es el campo; `ancho`, el parámetro."],
        starter_code: r#"class Rectangulo {
    private int ancho;
    private int alto;

    Rectangulo(int ancho, int alto) {
        // TODO: guarda los valores.
    }

    int area() {
        // TODO
        return 0;
    }
}

void main() {
    String[] lados = IO.readln().split(" ");
    var figura = new Rectangulo(Integer.parseInt(lados[0]), Integer.parseInt(lados[1]));
    IO.println(figura.area());
}
"#,
        reference_solution: r#"class Rectangulo {
    private int ancho;
    private int alto;

    Rectangulo(int ancho, int alto) {
        this.ancho = ancho;
        this.alto = alto;
    }

    int area() {
        return ancho * alto;
    }
}

void main() {
    String[] lados = IO.readln().split(" ");
    var figura = new Rectangulo(Integer.parseInt(lados[0]), Integer.parseInt(lados[1]));
    IO.println(figura.area());
}
"#,
        test_cases: &[
            case("ejemplo", "3 4\n", "12\n", true),
            case("uno", "1 9\n", "9\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-cuenta",
        title: "Una cuenta que se protege",
        difficulty: Difficulty::Medium,
        topic: "clases",
        level: 2,
        concepts: &["encapsulación", "throw"],
        description_md: "`ingresar` rechaza cantidades que no sean positivas y `retirar`, además, las mayores que el saldo. En esos casos lanza `IllegalArgumentException`, y el programa imprime `rechazado`.",
        examples: &[example(
            "ingresar 50\nretirar 80\nretirar 20",
            "rechazado\n30",
        )],
        constraints: &[],
        hints: &[
            "Comprueba primero y cambia el saldo después.",
            r#"`throw new IllegalArgumentException("motivo")` corta el método."#,
        ],
        starter_code: r#"class Cuenta {
    private int saldo;

    void ingresar(int cantidad) {
        // TODO: valida la cantidad.
        saldo += cantidad;
    }

    void retirar(int cantidad) {
        // TODO: valida la cantidad y el saldo.
        saldo -= cantidad;
    }

    int saldo() {
        return saldo;
    }
}

void main() {
    var cuenta = new Cuenta();
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        int cantidad = Integer.parseInt(partes[1]);
        try {
            if (partes[0].equals("ingresar")) cuenta.ingresar(cantidad);
            else cuenta.retirar(cantidad);
        } catch (IllegalArgumentException error) {
            IO.println("rechazado");
        }
    }
    IO.println(cuenta.saldo());
}
"#,
        reference_solution: r#"class Cuenta {
    private int saldo;

    void ingresar(int cantidad) {
        if (cantidad <= 0) throw new IllegalArgumentException("cantidad no válida");
        saldo += cantidad;
    }

    void retirar(int cantidad) {
        if (cantidad <= 0 || cantidad > saldo) {
            throw new IllegalArgumentException("cantidad no válida");
        }
        saldo -= cantidad;
    }

    int saldo() {
        return saldo;
    }
}

void main() {
    var cuenta = new Cuenta();
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        int cantidad = Integer.parseInt(partes[1]);
        try {
            if (partes[0].equals("ingresar")) cuenta.ingresar(cantidad);
            else cuenta.retirar(cantidad);
        } catch (IllegalArgumentException error) {
            IO.println("rechazado");
        }
    }
    IO.println(cuenta.saldo());
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "ingresar 50\nretirar 80\nretirar 20\n",
                "rechazado\n30\n",
                true,
            ),
            case(
                "limites",
                "ingresar -5\ningresar 10\nretirar 10\nretirar 0\n",
                "rechazado\nrechazado\n0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-animales",
        title: "Cada uno a su manera",
        difficulty: Difficulty::Easy,
        topic: "interfaces",
        level: 1,
        concepts: &["interface", "implements", "@Override"],
        description_md: "`Perro` y `Gato` implementan `Animal`. Completa los sonidos: `guau` y `miau`.",
        examples: &[example("perro gato", "guau\nmiau")],
        constraints: &[],
        hints: &[
            "La clase promete cumplir el contrato con `implements Animal`.",
            "El método de una interfaz es público: escribe `public`.",
        ],
        starter_code: r#"interface Animal {
    String sonido();
}

class Perro implements Animal {
    @Override
    public String sonido() {
        // TODO
        return "";
    }
}

// TODO: crea la clase Gato.

void main() {
    for (String nombre : IO.readln().split(" ")) {
        // TODO: usa Gato cuando el nombre sea "gato".
        Animal animal = new Perro();
        IO.println(animal.sonido());
    }
}
"#,
        reference_solution: r#"interface Animal {
    String sonido();
}

class Perro implements Animal {
    @Override
    public String sonido() {
        return "guau";
    }
}

class Gato implements Animal {
    @Override
    public String sonido() {
        return "miau";
    }
}

void main() {
    for (String nombre : IO.readln().split(" ")) {
        Animal animal = nombre.equals("gato") ? new Gato() : new Perro();
        IO.println(animal.sonido());
    }
}
"#,
        test_cases: &[
            case("ejemplo", "perro gato\n", "guau\nmiau\n", true),
            case("gatos", "gato gato\n", "miau\nmiau\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-sueldos",
        title: "Sueldos de cada tipo",
        difficulty: Difficulty::Medium,
        topic: "herencia",
        level: 2,
        concepts: &["extends", "super", "abstract"],
        description_md: "`Fijo` cobra su sueldo y `PorHoras`, 20 por hora. Las dos heredan de `Empleado`. Imprime `NOMBRE: SUELDO` por cada línea.",
        examples: &[example(
            "fijo Ada 1500\nhoras Alan 10",
            "Ada: 1500\nAlan: 200",
        )],
        constraints: &[],
        hints: &[
            "El constructor de la subclase empieza con `super(nombre)`.",
            "Un método `abstract` obliga a cada subclase a escribir el suyo.",
        ],
        starter_code: r#"abstract class Empleado {
    private final String nombre;

    Empleado(String nombre) {
        this.nombre = nombre;
    }

    abstract int sueldo();

    String resumen() {
        return nombre + ": " + sueldo();
    }
}

class Fijo extends Empleado {
    private final int sueldo;

    Fijo(String nombre, int sueldo) {
        super(nombre);
        this.sueldo = sueldo;
    }

    @Override
    int sueldo() {
        return sueldo;
    }
}

class PorHoras extends Empleado {
    private final int horas;

    PorHoras(String nombre, int horas) {
        // TODO: pasa el nombre correcto a la clase base.
        super("");
        this.horas = horas;
    }

    @Override
    int sueldo() {
        // TODO
        return horas;
    }
}

void main() {
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        int cantidad = Integer.parseInt(partes[2]);
        Empleado empleado = partes[0].equals("fijo")
            ? new Fijo(partes[1], cantidad)
            : new PorHoras(partes[1], cantidad);
        IO.println(empleado.resumen());
    }
}
"#,
        reference_solution: r#"abstract class Empleado {
    private final String nombre;

    Empleado(String nombre) {
        this.nombre = nombre;
    }

    abstract int sueldo();

    String resumen() {
        return nombre + ": " + sueldo();
    }
}

class Fijo extends Empleado {
    private final int sueldo;

    Fijo(String nombre, int sueldo) {
        super(nombre);
        this.sueldo = sueldo;
    }

    @Override
    int sueldo() {
        return sueldo;
    }
}

class PorHoras extends Empleado {
    private final int horas;

    PorHoras(String nombre, int horas) {
        super(nombre);
        this.horas = horas;
    }

    @Override
    int sueldo() {
        return horas * 20;
    }
}

void main() {
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        int cantidad = Integer.parseInt(partes[2]);
        Empleado empleado = partes[0].equals("fijo")
            ? new Fijo(partes[1], cantidad)
            : new PorHoras(partes[1], cantidad);
        IO.println(empleado.resumen());
    }
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "fijo Ada 1500\nhoras Alan 10\n",
                "Ada: 1500\nAlan: 200\n",
                true,
            ),
            case("cero", "horas Grace 0\n", "Grace: 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-punto",
        title: "Un record",
        difficulty: Difficulty::Easy,
        topic: "records",
        level: 1,
        concepts: &["record", "métodos"],
        description_md: "Convierte `Punto` en un record con `x` e `y`, y añade `distancia`, los pasos hasta el origen: `|x| + |y|`.",
        examples: &[example("3 -4", "Punto[x=3, y=-4]\n7")],
        constraints: &[],
        hints: &[
            "`record Punto(int x, int y) { … }` ya trae constructor y `toString`.",
            "`Math.abs` quita el signo.",
        ],
        starter_code: r#"// TODO: guarda también `y` y calcula la distancia.
record Punto(int x) {
    int distancia() {
        return x;
    }
}

void main() {
    String[] partes = IO.readln().split(" ");
    int x = Integer.parseInt(partes[0]);
    int y = Integer.parseInt(partes[1]);
    var punto = new Punto(x);
    IO.println(punto);
    IO.println(punto.distancia());
}
"#,
        reference_solution: r#"record Punto(int x, int y) {
    int distancia() {
        return Math.abs(x) + Math.abs(y);
    }
}

void main() {
    String[] partes = IO.readln().split(" ");
    int x = Integer.parseInt(partes[0]);
    int y = Integer.parseInt(partes[1]);
    var punto = new Punto(x, y);
    IO.println(punto);
    IO.println(punto.distancia());
}
"#,
        test_cases: &[
            case("ejemplo", "3 -4\n", "Punto[x=3, y=-4]\n7\n", true),
            case("origen", "0 0\n", "Punto[x=0, y=0]\n0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-prioridad",
        title: "Un enum con datos",
        difficulty: Difficulty::Medium,
        topic: "enums",
        level: 2,
        concepts: &["enum", "constructor", "valueOf"],
        description_md: "Cada prioridad tiene sus días de plazo: `ALTA` 1, `MEDIA` 3 y `BAJA` 7. Imprime el plazo de cada una.",
        examples: &[example("ALTA baja", "ALTA 1\nBAJA 7")],
        constraints: &[],
        hints: &[
            "Los datos van entre paréntesis: `ALTA(1)`.",
            "`Prioridad.valueOf(texto)` busca por nombre, en mayúsculas.",
        ],
        starter_code: r#"enum Prioridad {
    // TODO: da a cada una su plazo.
    ALTA(0), MEDIA(0), BAJA(0);

    private final int dias;

    Prioridad(int dias) {
        this.dias = dias;
    }

    int dias() {
        return dias;
    }
}

void main() {
    for (String texto : IO.readln().split(" ")) {
        // TODO: admite también minúsculas.
        Prioridad prioridad = Prioridad.valueOf(texto);
        IO.println(prioridad + " " + prioridad.dias());
    }
}
"#,
        reference_solution: r#"enum Prioridad {
    ALTA(1), MEDIA(3), BAJA(7);

    private final int dias;

    Prioridad(int dias) {
        this.dias = dias;
    }

    int dias() {
        return dias;
    }
}

void main() {
    for (String texto : IO.readln().split(" ")) {
        Prioridad prioridad = Prioridad.valueOf(texto.toUpperCase());
        IO.println(prioridad + " " + prioridad.dias());
    }
}
"#,
        test_cases: &[
            case("ejemplo", "ALTA baja\n", "ALTA 1\nBAJA 7\n", true),
            case("media", "Media\n", "MEDIA 3\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-pagos",
        title: "Patrones en switch",
        difficulty: Difficulty::Hard,
        topic: "records y enums",
        level: 3,
        concepts: &["sealed", "patrones", "when"],
        description_md: "Describe cada pago: `efectivo N`, `tarjeta al contado` (una cuota) o `tarjeta en N cuotas`.",
        examples: &[example(
            "efectivo 50\ntarjeta 1\ntarjeta 3",
            "efectivo 50\ntarjeta al contado\ntarjeta en 3 cuotas",
        )],
        constraints: &[],
        hints: &[
            "`case Tarjeta(int cuotas) when cuotas > 1 ->` abre el record y añade una condición.",
            "El caso con `when` va antes que el general.",
            "La interfaz es `sealed`: no hace falta `default`.",
        ],
        starter_code: r#"sealed interface Pago permits Efectivo, Tarjeta {}

record Efectivo(int cantidad) implements Pago {}

record Tarjeta(int cuotas) implements Pago {}

String describir(Pago pago) {
    return switch (pago) {
        case Efectivo(int cantidad) -> "efectivo " + cantidad;
        // TODO: distingue una cuota de varias.
        case Tarjeta tarjeta -> "tarjeta";
    };
}

void main() {
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        int numero = Integer.parseInt(partes[1]);
        IO.println(describir(partes[0].equals("efectivo") ? new Efectivo(numero) : new Tarjeta(numero)));
    }
}
"#,
        reference_solution: r#"sealed interface Pago permits Efectivo, Tarjeta {}

record Efectivo(int cantidad) implements Pago {}

record Tarjeta(int cuotas) implements Pago {}

String describir(Pago pago) {
    return switch (pago) {
        case Efectivo(int cantidad) -> "efectivo " + cantidad;
        case Tarjeta(int cuotas) when cuotas > 1 -> "tarjeta en " + cuotas + " cuotas";
        case Tarjeta _ -> "tarjeta al contado";
    };
}

void main() {
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        int numero = Integer.parseInt(partes[1]);
        IO.println(describir(partes[0].equals("efectivo") ? new Efectivo(numero) : new Tarjeta(numero)));
    }
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "efectivo 50\ntarjeta 1\ntarjeta 3\n",
                "efectivo 50\ntarjeta al contado\ntarjeta en 3 cuotas\n",
                true,
            ),
            case("dos", "tarjeta 2\n", "tarjeta en 2 cuotas\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-sin-repetidos",
        title: "Sin repetidos",
        difficulty: Difficulty::Easy,
        topic: "colecciones",
        level: 1,
        concepts: &["Set", "LinkedHashSet"],
        description_md: "Imprime las palabras sin repetir, en el orden en que aparecen por primera vez.",
        examples: &[example("pan sal pan ajo sal", "pan sal ajo")],
        constraints: &[],
        hints: &[
            "Un `Set` no admite repetidos.",
            "`HashSet` no guarda el orden; `LinkedHashSet`, sí.",
        ],
        starter_code: r#"void main() {
    List<String> palabras = List.of(IO.readln().split(" "));

    // TODO: quita los repetidos sin perder el orden.
    var unicas = palabras;
    IO.println(String.join(" ", unicas));
}
"#,
        reference_solution: r#"void main() {
    List<String> palabras = List.of(IO.readln().split(" "));

    var unicas = new LinkedHashSet<>(palabras);
    IO.println(String.join(" ", unicas));
}
"#,
        test_cases: &[
            case("ejemplo", "pan sal pan ajo sal\n", "pan sal ajo\n", true),
            case("orden", "z a z\n", "z a\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-agrupar",
        title: "Agrupar por inicial",
        difficulty: Difficulty::Medium,
        topic: "colecciones",
        level: 2,
        concepts: &["Map", "TreeMap", "computeIfAbsent"],
        description_md: "Agrupa las palabras por su primera letra e imprime `LETRA: PALABRAS`, con las letras en orden alfabético y las palabras en el de llegada.",
        examples: &[example("sol mar sal", "m: mar\ns: sol sal")],
        constraints: &[],
        hints: &[
            "`TreeMap` mantiene las claves ordenadas.",
            "`computeIfAbsent(clave, _ -> new ArrayList<>())` crea la lista si falta y la devuelve.",
        ],
        starter_code: r#"void main() {
    Map<Character, List<String>> grupos = new TreeMap<>();
    for (String palabra : IO.readln().split(" ")) {
        // TODO: añade la palabra a su grupo.
        grupos.put(palabra.charAt(0), List.of(palabra));
    }
    for (var grupo : grupos.entrySet()) {
        IO.println(grupo.getKey() + ": " + String.join(" ", grupo.getValue()));
    }
}
"#,
        reference_solution: r#"void main() {
    Map<Character, List<String>> grupos = new TreeMap<>();
    for (String palabra : IO.readln().split(" ")) {
        grupos.computeIfAbsent(palabra.charAt(0), _ -> new ArrayList<>()).add(palabra);
    }
    for (var grupo : grupos.entrySet()) {
        IO.println(grupo.getKey() + ": " + String.join(" ", grupo.getValue()));
    }
}
"#,
        test_cases: &[
            case("ejemplo", "sol mar sal\n", "m: mar\ns: sol sal\n", true),
            case("uno", "uva\n", "u: uva\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-pila",
        title: "Una pila genérica",
        difficulty: Difficulty::Hard,
        topic: "genéricos",
        level: 3,
        concepts: &["<T>", "clase genérica"],
        description_md: "Completa `Pila<T>`: `apilar`, `sacar` (lanza `NoSuchElementException` si está vacía) y `estaVacia`. El programa la usa para invertir una frase.",
        examples: &[example("uno dos tres", "tres dos uno\nvacía")],
        constraints: &[],
        hints: &[
            "Guarda los elementos en un `ArrayList<T>`.",
            "`removeLast()` quita y devuelve el último, y ya lanza esa excepción si no hay.",
        ],
        starter_code: r#"class Pila<T> {
    private final List<T> elementos = new ArrayList<>();

    void apilar(T elemento) {
        // TODO
    }

    T sacar() {
        // TODO
        return null;
    }

    boolean estaVacia() {
        return elementos.isEmpty();
    }
}

void main() {
    var pila = new Pila<String>();
    for (String palabra : IO.readln().split(" ")) pila.apilar(palabra);

    var partes = new ArrayList<String>();
    while (!pila.estaVacia()) partes.add(pila.sacar());
    IO.println(String.join(" ", partes));

    try {
        pila.sacar();
        IO.println("sin error");
    } catch (NoSuchElementException error) {
        IO.println("vacía");
    }
}
"#,
        reference_solution: r#"class Pila<T> {
    private final List<T> elementos = new ArrayList<>();

    void apilar(T elemento) {
        elementos.add(elemento);
    }

    T sacar() {
        return elementos.removeLast();
    }

    boolean estaVacia() {
        return elementos.isEmpty();
    }
}

void main() {
    var pila = new Pila<String>();
    for (String palabra : IO.readln().split(" ")) pila.apilar(palabra);

    var partes = new ArrayList<String>();
    while (!pila.estaVacia()) partes.add(pila.sacar());
    IO.println(String.join(" ", partes));

    try {
        pila.sacar();
        IO.println("sin error");
    } catch (NoSuchElementException error) {
        IO.println("vacía");
    }
}
"#,
        test_cases: &[
            case("ejemplo", "uno dos tres\n", "tres dos uno\nvacía\n", true),
            case("una", "hola\n", "hola\nvacía\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-entero-seguro",
        title: "Un entero que nunca falla",
        difficulty: Difficulty::Easy,
        topic: "excepciones",
        level: 1,
        concepts: &["try", "catch", "NumberFormatException"],
        description_md: "Escribe `leerEntero`, que devuelve el número o, si el texto no lo es, el valor por defecto. Imprime cada resultado usando -1.",
        examples: &[example("42 hola 7", "42\n-1\n7")],
        constraints: &[],
        hints: &[
            "`Integer.parseInt` lanza `NumberFormatException`.",
            "Captura solo esa excepción, no `Exception`.",
        ],
        starter_code: r#"int leerEntero(String texto, int porDefecto) {
    // TODO: captura el error.
    return Integer.parseInt(texto);
}

void main() {
    for (String texto : IO.readln().split(" ")) {
        IO.println(leerEntero(texto, -1));
    }
}
"#,
        reference_solution: r#"int leerEntero(String texto, int porDefecto) {
    try {
        return Integer.parseInt(texto);
    } catch (NumberFormatException error) {
        return porDefecto;
    }
}

void main() {
    for (String texto : IO.readln().split(" ")) {
        IO.println(leerEntero(texto, -1));
    }
}
"#,
        test_cases: &[
            case("ejemplo", "42 hola 7\n", "42\n-1\n7\n", true),
            case("decimal", "3.5 -8\n", "-1\n-8\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-stock",
        title: "Una excepción propia",
        difficulty: Difficulty::Medium,
        topic: "excepciones",
        level: 2,
        concepts: &["throw", "extends RuntimeException"],
        description_md: "Crea `StockAgotado`, que guarda cuántas unidades faltan. `vender` la lanza si no hay suficientes. Imprime las que quedan o `faltan N`.",
        examples: &[example("10\n4 8 6", "6\nfaltan 2\n0")],
        constraints: &[],
        hints: &[
            "Hereda de `RuntimeException` y llama a `super(mensaje)`.",
            "Guarda el dato en un campo `final` y dale un método para leerlo.",
        ],
        starter_code: r#"class StockAgotado extends RuntimeException {
    private final int faltan;

    StockAgotado(int faltan) {
        super("faltan " + faltan);
        this.faltan = faltan;
    }

    int faltan() {
        return faltan;
    }
}

int vender(int stock, int cantidad) {
    // TODO: lanza StockAgotado si no hay suficientes.
    return stock - cantidad;
}

void main() {
    int stock = Integer.parseInt(IO.readln());
    for (String texto : IO.readln().split(" ")) {
        // TODO: captura el error.
        stock = vender(stock, Integer.parseInt(texto));
        IO.println(stock);
    }
}
"#,
        reference_solution: r#"class StockAgotado extends RuntimeException {
    private final int faltan;

    StockAgotado(int faltan) {
        super("faltan " + faltan);
        this.faltan = faltan;
    }

    int faltan() {
        return faltan;
    }
}

int vender(int stock, int cantidad) {
    if (cantidad > stock) throw new StockAgotado(cantidad - stock);
    return stock - cantidad;
}

void main() {
    int stock = Integer.parseInt(IO.readln());
    for (String texto : IO.readln().split(" ")) {
        try {
            stock = vender(stock, Integer.parseInt(texto));
            IO.println(stock);
        } catch (StockAgotado error) {
            IO.println("faltan " + error.faltan());
        }
    }
}
"#,
        test_cases: &[
            case("ejemplo", "10\n4 8 6\n", "6\nfaltan 2\n0\n", true),
            case("justo", "3\n3 1\n", "0\nfaltan 1\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-csv",
        title: "Leer un archivo con errores",
        difficulty: Difficulty::Hard,
        topic: "archivos",
        level: 3,
        concepts: &["Files", "try con recursos", "throws"],
        description_md: "El programa guarda la entrada en un archivo. Léelo línea a línea con `try` con recursos y suma los precios de `nombre,precio`, ignorando las líneas mal escritas. Imprime el total y cuántas has ignorado.",
        examples: &[example("pan,2\nqueso\nmiel,8\nsal,x", "10 2")],
        constraints: &[],
        hints: &[
            "`try (var lector = Files.newBufferedReader(ruta)) { … }` lo cierra solo.",
            "`readLine()` devuelve `null` al llegar al final.",
            "Una línea puede fallar por no tener coma o porque el precio no sea un número.",
        ],
        starter_code: r#"void main() throws IOException {
    Path ruta = Files.createTempFile("precios", ".csv");
    String entrada = new String(System.in.readAllBytes(), StandardCharsets.UTF_8);
    Files.writeString(ruta, entrada);

    int total = 0;
    int ignoradas = 0;
    // TODO: abre el archivo y suma los precios.
    Files.delete(ruta);
    IO.println(total + " " + ignoradas);
}
"#,
        reference_solution: r#"void main() throws IOException {
    Path ruta = Files.createTempFile("precios", ".csv");
    String entrada = new String(System.in.readAllBytes(), StandardCharsets.UTF_8);
    Files.writeString(ruta, entrada);

    int total = 0;
    int ignoradas = 0;
    try (var lector = Files.newBufferedReader(ruta)) {
        String linea;
        while ((linea = lector.readLine()) != null) {
            String[] partes = linea.split(",");
            try {
                total += Integer.parseInt(partes[1]);
            } catch (ArrayIndexOutOfBoundsException | NumberFormatException error) {
                ignoradas++;
            }
        }
    }
    Files.delete(ruta);
    IO.println(total + " " + ignoradas);
}
"#,
        test_cases: &[
            case("ejemplo", "pan,2\nqueso\nmiel,8\nsal,x\n", "10 2\n", true),
            case("bien", "a,1\nb,2\n", "3 0\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-palabras-largas",
        title: "Filtrar y transformar",
        difficulty: Difficulty::Easy,
        topic: "streams",
        level: 1,
        concepts: &["filter", "map", "toList"],
        description_md: "Con un stream, quédate con las palabras de más de 4 letras y pásalas a mayúsculas. Imprime la lista.",
        examples: &[example("sol estrella luna planeta", "[ESTRELLA, PLANETA]")],
        constraints: &[],
        hints: &[
            "`filter` recibe una condición: `p -> p.length() > 4`.",
            "`String::toUpperCase` es lo mismo que `p -> p.toUpperCase()`.",
        ],
        starter_code: r#"void main() {
    List<String> palabras = List.of(IO.readln().split(" "));

    // TODO: filtra y transforma.
    List<String> largas = palabras;
    IO.println(largas);
}
"#,
        reference_solution: r#"void main() {
    List<String> palabras = List.of(IO.readln().split(" "));

    List<String> largas = palabras.stream()
        .filter(palabra -> palabra.length() > 4)
        .map(String::toUpperCase)
        .toList();
    IO.println(largas);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "sol estrella luna planeta\n",
                "[ESTRELLA, PLANETA]\n",
                true,
            ),
            case("ninguna", "sol mar\n", "[]\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-ventas",
        title: "Total por tienda",
        difficulty: Difficulty::Medium,
        topic: "streams",
        level: 2,
        concepts: &["groupingBy", "summingInt"],
        description_md: "Suma los importes de cada tienda con `Collectors.groupingBy` e imprime el mapa, ordenado por nombre.",
        examples: &[example("sur 5\nnorte 10\nsur 7", "{norte=10, sur=12}")],
        constraints: &[],
        hints: &[
            "El segundo argumento de `groupingBy` puede ser `TreeMap::new`.",
            "El tercero dice qué hacer con cada grupo: `Collectors.summingInt(…)`.",
        ],
        starter_code: r#"record Venta(String tienda, int importe) {}

void main() {
    var ventas = new ArrayList<Venta>();
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        ventas.add(new Venta(partes[0], Integer.parseInt(partes[1])));
    }

    // TODO: agrupa y suma.
    Map<String, Integer> totales = new TreeMap<>();
    IO.println(totales);
}
"#,
        reference_solution: r#"record Venta(String tienda, int importe) {}

void main() {
    var ventas = new ArrayList<Venta>();
    String linea;
    while ((linea = IO.readln()) != null) {
        String[] partes = linea.split(" ");
        ventas.add(new Venta(partes[0], Integer.parseInt(partes[1])));
    }

    Map<String, Integer> totales = ventas.stream()
        .collect(Collectors.groupingBy(
            Venta::tienda, TreeMap::new, Collectors.summingInt(Venta::importe)));
    IO.println(totales);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "sur 5\nnorte 10\nsur 7\n",
                "{norte=10, sur=12}\n",
                true,
            ),
            case("una", "este 3\n", "{este=3}\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-optional",
        title: "Buscar con Optional",
        difficulty: Difficulty::Medium,
        topic: "Optional",
        level: 2,
        concepts: &["findFirst", "map", "orElse"],
        description_md: "Devuelve la primera palabra que empieza por el prefijo. Imprime su longitud o `no está`. La entrada trae el prefijo y, en otra línea, las palabras.",
        examples: &[example("ma\nsol mar mapa", "mar 3")],
        constraints: &[],
        hints: &[
            "`findFirst()` devuelve un `Optional`.",
            "`map(…)` transforma el valor solo si existe y `orElse(…)` da la alternativa.",
        ],
        starter_code: r#"Optional<String> buscar(List<String> palabras, String prefijo) {
    // TODO
    return Optional.empty();
}

void main() {
    String prefijo = IO.readln();
    List<String> palabras = List.of(IO.readln().split(" "));
    IO.println(buscar(palabras, prefijo).map(p -> p + " " + p.length()).orElse("no está"));
}
"#,
        reference_solution: r#"Optional<String> buscar(List<String> palabras, String prefijo) {
    return palabras.stream().filter(p -> p.startsWith(prefijo)).findFirst();
}

void main() {
    String prefijo = IO.readln();
    List<String> palabras = List.of(IO.readln().split(" "));
    IO.println(buscar(palabras, prefijo).map(p -> p + " " + p.length()).orElse("no está"));
}
"#,
        test_cases: &[
            case("ejemplo", "ma\nsol mar mapa\n", "mar 3\n", true),
            case("falta", "z\nsol mar\n", "no está\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-dos-tareas",
        title: "Tareas con Future",
        difficulty: Difficulty::Easy,
        topic: "concurrencia",
        level: 1,
        concepts: &["ExecutorService", "Future", "get"],
        description_md: "Entrega las dos tareas al ejecutor e imprime sus resultados en orden: la suma y el producto de los números.",
        examples: &[example("2 3 4", "9\n24")],
        constraints: &[],
        hints: &[
            "`ejecutor.submit(() -> …)` devuelve un `Future`.",
            "`get()` espera a que termine y da el resultado.",
        ],
        starter_code: r#"int sumar(int[] numeros) {
    return Arrays.stream(numeros).sum();
}

int multiplicar(int[] numeros) {
    return Arrays.stream(numeros).reduce(1, (a, b) -> a * b);
}

void main() throws Exception {
    int[] numeros = Arrays.stream(IO.readln().split(" ")).mapToInt(Integer::parseInt).toArray();
    try (var ejecutor = Executors.newVirtualThreadPerTaskExecutor()) {
        Future<Integer> suma = ejecutor.submit(() -> sumar(numeros));
        // TODO: entrega también la multiplicación e imprime los dos resultados.
        IO.println(suma.get());
    }
}
"#,
        reference_solution: r#"int sumar(int[] numeros) {
    return Arrays.stream(numeros).sum();
}

int multiplicar(int[] numeros) {
    return Arrays.stream(numeros).reduce(1, (a, b) -> a * b);
}

void main() throws Exception {
    int[] numeros = Arrays.stream(IO.readln().split(" ")).mapToInt(Integer::parseInt).toArray();
    try (var ejecutor = Executors.newVirtualThreadPerTaskExecutor()) {
        Future<Integer> suma = ejecutor.submit(() -> sumar(numeros));
        Future<Integer> producto = ejecutor.submit(() -> multiplicar(numeros));
        IO.println(suma.get());
        IO.println(producto.get());
    }
}
"#,
        test_cases: &[
            case("ejemplo", "2 3 4\n", "9\n24\n", true),
            case("uno", "7\n", "7\n7\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PATH,
        lesson_slug: None,
        slug: "java-visitas",
        title: "Contar sin perder ninguna",
        difficulty: Difficulty::Medium,
        topic: "concurrencia",
        level: 2,
        concepts: &["AtomicInteger", "ConcurrentHashMap"],
        description_md: "Mil tareas por página suman visitas a la vez. Cambia el mapa y el contador por versiones seguras. Imprime el mapa y el total.",
        examples: &[example("inicio blog", "{blog=1000, inicio=1000}\n2000")],
        constraints: &[],
        hints: &[
            "`HashMap` y `int[]` pierden sumas si varios hilos escriben a la vez.",
            "`ConcurrentSkipListMap` es seguro y además está ordenado; `merge(clave, 1, Integer::sum)` suma de una vez.",
            "`AtomicInteger` tiene `incrementAndGet()`.",
        ],
        starter_code: r#"void main() {
    String[] paginas = IO.readln().split(" ");
    // TODO: usa clases preparadas para varios hilos.
    var visitas = new TreeMap<String, Integer>();
    int total = 0;

    try (var ejecutor = Executors.newVirtualThreadPerTaskExecutor()) {
        for (String pagina : paginas) {
            for (int i = 0; i < 1000; i++) {
                ejecutor.submit(() -> {
                    // TODO: suma una visita a la página y al total.
                });
            }
        }
    }
    IO.println(visitas);
    IO.println(total);
}
"#,
        reference_solution: r#"void main() {
    String[] paginas = IO.readln().split(" ");
    var visitas = new ConcurrentSkipListMap<String, Integer>();
    var total = new AtomicInteger();

    try (var ejecutor = Executors.newVirtualThreadPerTaskExecutor()) {
        for (String pagina : paginas) {
            for (int i = 0; i < 1000; i++) {
                ejecutor.submit(() -> {
                    visitas.merge(pagina, 1, Integer::sum);
                    total.incrementAndGet();
                });
            }
        }
    }
    IO.println(visitas);
    IO.println(total);
}
"#,
        test_cases: &[
            case(
                "ejemplo",
                "inicio blog\n",
                "{blog=1000, inicio=1000}\n2000\n",
                true,
            ),
            case("repetida", "a a b\n", "{a=2000, b=1000}\n3000\n", false),
        ],
    },
];

const PATHS: &[PathSeed] = &[PathSeed {
    slug: PATH,
    title: "Práctica de Java",
    description: "Ejercicios de cada lección de la ruta de Java.",
    level: 1,
}];

/// Catálogo de Java: solo ejercicios.
pub fn java_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "java",
            name: "Java",
            sdk_command: "java",
        },
        paths: PATHS,
        lessons: &[],
        exercises: EXERCISES,
    }
}
