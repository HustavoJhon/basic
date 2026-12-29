# Excepciones en C#

Una excepción es un error que impide continuar. Si nadie la trata, el programa termina.

## try, catch y finally

```csharp
Console.WriteLine(Dividir("10", "2"));      // 5
Console.WriteLine(Dividir("10", "0"));      // No se puede dividir entre cero
Console.WriteLine(Dividir("10", "hola"));   // Eso no es un número

static string Dividir(string a, string b)
{
    try
    {
        return (int.Parse(a) / int.Parse(b)).ToString();
    }
    catch (FormatException)
    {
        return "Eso no es un número";
    }
    catch (DivideByZeroException)
    {
        return "No se puede dividir entre cero";
    }
}
```

Los `catch` se prueban en orden, así que van de más concreto a más general. `finally`
se ejecuta siempre, haya error o no.

| Excepción | Cuándo aparece |
|---|---|
| `FormatException` | el texto no tiene el formato esperado |
| `DivideByZeroException` | división entera entre cero |
| `IndexOutOfRangeException` | posición inexistente en un arreglo |
| `KeyNotFoundException` | clave inexistente en un diccionario |
| `NullReferenceException` | se usa un objeto que es `null` |
| `ArgumentException` | argumento no válido |
| `InvalidOperationException` | el objeto no está en un estado adecuado |

Solo la división entera falla: con `double`, `1.0 / 0` da infinito.

## Lanzar excepciones

```csharp
try
{
    Registrar(10);
}
catch (EdadNoValidaException error)
{
    Console.WriteLine($"{error.Message} ({error.Edad})");   // Debe ser mayor de edad (10)
}

static void Registrar(int edad)
{
    if (edad < 18) throw new EdadNoValidaException(edad);
}

class EdadNoValidaException(int edad) : Exception("Debe ser mayor de edad")
{
    public int Edad { get; } = edad;
}
```

- Para volver a lanzar el mismo error usa `throw;`. Con `throw error;` se pierde dónde
  se produjo.
- Captura solo lo que puedas resolver. Un `catch` vacío esconde el problema.
- Si el fallo es de esperar, como un número mal escrito, evita la excepción con
  `TryParse`.

## Filtrar con when

```csharp
try
{
    throw new InvalidOperationException("tiempo agotado");
}
catch (InvalidOperationException error) when (error.Message.Contains("tiempo"))
{
    Console.WriteLine("Reintentar");   // Reintentar
}
```

## using: cerrar siempre los recursos

Archivos, conexiones y navegadores automatizados hay que cerrarlos aunque algo falle.
`using` lo hace al salir del bloque, sin escribir un `finally`.

```csharp
string ruta = Path.GetTempFileName();

using (var escritor = new StreamWriter(ruta))
{
    escritor.WriteLine("primera línea");
}

using var lector = new StreamReader(ruta);   // se cierra al final del ámbito
Console.WriteLine(lector.ReadLine());        // primera línea
```

Sirve con cualquier clase que cumpla la interfaz `IDisposable`.

Sigue con [LINQ](linq.md).
