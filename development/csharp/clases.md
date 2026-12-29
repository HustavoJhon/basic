# Clases en C#

Una clase reúne los datos de algo y lo que sabe hacer. Un objeto es un ejemplar
concreto, creado con `new`.

```csharp
var ada = new Persona { Nombre = "Ada", AnioNacimiento = 1990 };
ada.Saludar();                   // Hola, soy Ada
Console.WriteLine(ada.EdadEn(2020));   // 30

class Persona
{
    public string Nombre { get; set; } = "";
    public int AnioNacimiento { get; set; }

    public void Saludar() => Console.WriteLine($"Hola, soy {Nombre}");

    public int EdadEn(int anio) => anio - AnioNacimiento;
}
```

## Ocultar los datos

Los campos se declaran `private` para que nadie los deje en un estado no válido. En
otros lenguajes se escriben métodos `GetX` y `SetX`; en C# se usan **propiedades**.

```csharp
var cuenta = new Cuenta("Ada");
cuenta.Ingresar(100);
Console.WriteLine($"{cuenta.Titular}: {cuenta.Saldo}");   // Ada: 100
// cuenta.Saldo = 500;   no compila: el set es privado

class Cuenta
{
    public string Titular { get; }
    public decimal Saldo { get; private set; }

    public Cuenta(string titular)
    {
        Titular = titular;
    }

    public void Ingresar(decimal cantidad)
    {
        if (cantidad <= 0)
            throw new ArgumentException("La cantidad debe ser positiva");
        Saldo += cantidad;
    }
}
```

El **constructor** se llama igual que la clase y exige los datos imprescindibles.

| Visibilidad | Se accede desde |
|---|---|
| `private` | la propia clase (por defecto en sus miembros) |
| `protected` | la clase y las que heredan de ella |
| `internal` | el mismo proyecto |
| `public` | cualquier sitio |

## Objetos dentro de objetos

```csharp
var superman = new SuperHeroe("Superman", "Metrópolis");
superman.Poderes.Add(new Poder("Volar", Nivel.Dos));
superman.Poderes.Add(new Poder("Superfuerza", Nivel.Tres));

foreach (Poder poder in superman.Poderes)
    Console.WriteLine($"{poder.Nombre}: {poder.Nivel}");

class SuperHeroe(string nombre, string ciudad)
{
    public string Nombre { get; } = nombre;
    public string Ciudad { get; } = ciudad;
    public List<Poder> Poderes { get; } = [];
}

record Poder(string Nombre, Nivel Nivel);

enum Nivel { Uno, Dos, Tres }
```

Los parámetros junto al nombre de la clase forman un **constructor primario**: la
versión corta cuando solo se reparten valores.

## static

Un miembro `static` pertenece a la clase y no a cada objeto. Se usa sin `new`, como
`Math.Sqrt(16)`. Encaja en utilidades que no guardan datos.

## struct y record

- `class`: se asigna por **referencia**. Dos variables pueden apuntar al mismo objeto.
- `struct`: se asigna por **valor**. Cada variable tiene su copia; para datos pequeños.
- `record`: una clase para transportar datos, que se compara por su contenido.

```csharp
var a = new Libro("Dune", 1965);
var b = new Libro("Dune", 1965);
Console.WriteLine(a == b);                 // True, mismo contenido
Console.WriteLine(a with { Anio = 2000 }); // Libro { Titulo = Dune, Anio = 2000 }

var p = new Punto { X = 1 };
var q = p;
q.X = 9;
Console.WriteLine(p.X);                    // 1, q es una copia

record Libro(string Titulo, int Anio);

struct Punto
{
    public int X;
}
```

Sigue con [herencia e interfaces](herencia_e_interfaces.md).
