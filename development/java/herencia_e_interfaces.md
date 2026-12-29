# Herencia e interfaces en Java

## Interfaces

Una interfaz dice **qué** se puede hacer, sin decir cómo. Las clases que la implementan
lo concretan.

```java
interface Notificador {
    String enviar(String mensaje);

    default String enviarUrgente(String mensaje) {
        return enviar("URGENTE: " + mensaje);
    }
}

class Correo implements Notificador {
    @Override
    public String enviar(String mensaje) {
        return "correo → " + mensaje;
    }
}

class Sms implements Notificador {
    @Override
    public String enviar(String mensaje) {
        return "sms → " + mensaje;
    }
}

void main() {
    List<Notificador> canales = List.of(new Correo(), new Sms());
    for (Notificador canal : canales) {
        IO.println(canal.enviar("hola"));
    }
    IO.println(new Sms().enviarUrgente("servidor caído")); // sms → URGENTE: servidor caído
}
```

El bucle no sabe qué clase hay detrás: llama a `enviar` y cada objeto responde a su
manera. Eso es el **polimorfismo**. Un método `default` ya trae su código.

Una clase puede implementar varias interfaces, pero solo heredar de una clase.

## Herencia

`extends` crea una clase a partir de otra. La subclase tiene todo lo de la base y puede
cambiarlo.

```java
class Empleado {
    protected final String nombre;
    private final double base;

    Empleado(String nombre, double base) {
        this.nombre = nombre;
        this.base = base;
    }

    double sueldo() {
        return base;
    }
}

class Vendedor extends Empleado {
    private final double comision;

    Vendedor(String nombre, double base, double comision) {
        super(nombre, base); // constructor de la clase base
        this.comision = comision;
    }

    @Override
    double sueldo() {
        return super.sueldo() + comision;
    }
}

void main() {
    Empleado persona = new Vendedor("Ada", 1000, 250);
    IO.println(persona.nombre + " " + persona.sueldo()); // Ada 1250.0
}
```

`@Override` es opcional pero conviene ponerlo siempre: si te equivocas en el nombre del
método, el compilador avisa.

## Clases abstractas

No se pueden crear directamente. Reúnen lo común y dejan huecos a las subclases.

```java
abstract class Informe {
    final String generar() {
        return "== " + titulo() + " ==\n" + cuerpo();
    }

    protected abstract String titulo();

    protected abstract String cuerpo();
}

class InformeVentas extends Informe {
    @Override
    protected String titulo() {
        return "Ventas";
    }

    @Override
    protected String cuerpo() {
        return "Total: 300";
    }
}

void main() {
    IO.println(new InformeVentas().generar());
}
```

`final` en un método impide cambiarlo en las subclases; en una clase, impide heredar.

| | Interfaz | Clase abstracta |
|---|---|---|
| Campos propios de cada objeto | no | sí |
| Cuántas se pueden usar | varias | una |
| Sirve para | definir un contrato | compartir código y estado |

## Saber qué tipo es

```java
String describir(Object valor) {
    if (valor instanceof String texto) {
        return "texto de " + texto.length();
    }
    if (valor instanceof Integer numero && numero > 100) {
        return "número grande";
    }
    return "otra cosa";
}

void main() {
    IO.println(describir("hola")); // texto de 4
    IO.println(describir(500)); // número grande
    IO.println(describir(2.5)); // otra cosa
}
```

`instanceof` comprueba y crea la variable ya convertida. Si lo usas mucho para elegir
qué hacer, quizá falta un método en la interfaz.

## Componer antes que heredar

Hereda solo si puedes decir que uno **es** un caso del otro: un vendedor es un empleado.
Un coche **tiene** un motor, así que lo guarda en un campo:

```java
interface Motor {
    String arrancar();
}

class Coche {
    private final Motor motor;

    Coche(Motor motor) {
        this.motor = motor;
    }

    String arrancar() {
        return "Coche: " + motor.arrancar();
    }
}

void main() {
    var electrico = new Coche(() -> "silencio");
    IO.println(electrico.arrancar()); // Coche: silencio
}
```

El motor se puede cambiar sin tocar `Coche`, y en una prueba se usa uno falso. La flecha
es una [lambda](streams_y_lambdas.md): crea un `Motor` porque solo tiene un método.

## Practica

1. Crea la interfaz `Figura` con `area()` y dos clases que la implementen.
2. Añade un canal `Consola` a `Notificador` sin tocar el bucle.
3. Busca un ejemplo donde la herencia sea mala idea y resuélvelo con un campo.

Sigue con [records y enums](records_y_enums.md).
