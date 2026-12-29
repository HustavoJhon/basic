# Herencia e interfaces en C#

## Herencia

Una clase puede partir de otra: recibe lo que no es privado y añade o cambia lo que
necesite. Tiene sentido cuando se puede decir «es un»: una persona inglesa **es una**
persona.

```csharp
Persona[] personas = [new Persona("Cristian"), new PersonaInglesa("Brian")];
foreach (Persona persona in personas)
    persona.Saludar();
// Hola, soy Cristian
// Hi, I'm Brian

class Persona(string nombre)
{
    public string Nombre { get; } = nombre;

    public virtual void Saludar() => Console.WriteLine($"Hola, soy {Nombre}");
}

class PersonaInglesa(string nombre) : Persona(nombre)
{
    public override void Saludar() => Console.WriteLine($"Hi, I'm {Nombre}");
}
```

`virtual` permite que una clase hija cambie el método y `override` lo cambia. El
programa usa la versión del objeto real aunque la variable sea de tipo `Persona`: eso
es **polimorfismo**. `base.Saludar()` llama a la versión de la clase padre.

### new no es override

Con `new` el método de la clase hija solo **oculta** al otro. Cuál se ejecuta depende
del tipo de la variable, y eso casi nunca es lo que se quiere.

```csharp
Persona persona = new PersonaInglesa();
persona.Saludar();   // Hola: se ignora la versión inglesa

class Persona
{
    public void Saludar() => Console.WriteLine("Hola");
}

class PersonaInglesa : Persona
{
    public new void Saludar() => Console.WriteLine("Hi");
}
```

## Clases abstractas

No se pueden crear directamente. Reúnen lo común y obligan a completar el resto.

```csharp
Figura figura = new Cuadrado(3);
Console.WriteLine(figura.Describir());   // Área: 9

abstract class Figura
{
    public abstract double Area();

    public string Describir() => $"Área: {Area()}";
}

class Cuadrado(double lado) : Figura
{
    public override double Area() => lado * lado;
}
```

## Interfaces

Una interfaz es un contrato: dice qué se puede hacer, no cómo. Una clase hereda de una
sola clase, pero puede cumplir varias interfaces.

```csharp
Avisar(new Correo());    // Correo: Pedido listo
Avisar(new Consola());   // Consola: Pedido listo

static void Avisar(INotificador notificador) => notificador.Enviar("Pedido listo");

interface INotificador
{
    void Enviar(string mensaje);
}

class Correo : INotificador
{
    public void Enviar(string mensaje) => Console.WriteLine($"Correo: {mensaje}");
}

class Consola : INotificador
{
    public void Enviar(string mensaje) => Console.WriteLine($"Consola: {mensaje}");
}
```

`Avisar` no sabe qué notificador recibe. Se puede añadir otro sin modificarlo, y en las
pruebas se puede usar uno falso.

| Usa | Cuando |
|---|---|
| interfaz | clases distintas ofrecen la misma capacidad |
| clase abstracta | comparten además código y datos |
| composición | una cosa **tiene** otra, en vez de serlo |

Sigue con [excepciones](excepciones.md).
