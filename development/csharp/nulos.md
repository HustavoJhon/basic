# Nulos en C#

`null` significa «no hay nada». Usarlo como si hubiera algo lanza la excepción más famosa,
`NullReferenceException`. C# ayuda a evitarla **antes de ejecutar**.

## El signo ?

```csharp
string nombre = "Ada";   // nunca nulo
string? apodo = null;    // puede serlo

Console.WriteLine(nombre.Length);           // 3
Console.WriteLine(apodo?.Length ?? 0);      // 0
Console.WriteLine(apodo ?? "sin apodo");    // sin apodo

apodo ??= "la condesa";
Console.WriteLine(apodo);                   // la condesa
```

| Operador | Hace |
|---|---|
| `a?.B` | si `a` es nulo, el resultado es nulo; no falla |
| `a?[0]` | lo mismo con un índice |
| `a ?? b` | `a`, o `b` si `a` es nulo |
| `a ??= b` | le da valor solo si era nulo |
| `a!` | «confía en mí, no es nulo»; apaga el aviso, no comprueba nada |

En los proyectos nuevos, escribir `apodo.Length` sin comprobar produce un **aviso** del compilador
(`CS8602`). Conviene tratarlos como errores: `<TreatWarningsAsErrors>true</TreatWarningsAsErrors>`.

## El compilador sigue tus comprobaciones

```csharp
Console.WriteLine(Saludo(null));  // Hola, quien seas
Console.WriteLine(Saludo("Ada")); // Hola, Ada

static string Saludo(string? nombre)
{
    if (nombre is null)
        return "Hola, quien seas";

    // Aquí ya sabe que no es nulo.
    return $"Hola, {nombre.Trim()}";
}
```

## Números que pueden faltar

Un `int` siempre tiene un valor. `int?` añade la posibilidad de no tenerlo:

```csharp
int? edad = null;
Console.WriteLine(edad.HasValue);        // False
Console.WriteLine(edad > 18);            // False
Console.WriteLine(edad < 18);            // False
Console.WriteLine(edad.GetValueOrDefault(-1)); // -1

if (int.TryParse("36", out int leida))
    edad = leida;
Console.WriteLine(edad is int e ? e + 1 : 0); // 37
```

Comparar con un nulo da siempre `False`, en los dos sentidos.

## En la puerta

```csharp
try
{
    Registrar(null!);
}
catch (ArgumentNullException error)
{
    Console.WriteLine(error.ParamName); // correo
}

static void Registrar(string correo)
{
    ArgumentNullException.ThrowIfNull(correo);
    Console.WriteLine($"Registrado {correo}");
}
```

En una biblioteca que usan otros vale la pena: el aviso del compilador se puede ignorar y así el
error dice qué faltaba.

## Mejor sin nulos

- Una lista sin elementos es `[]`, no `null`. Quien la recibe hace `foreach` sin preguntar.
- Una propiedad que siempre debe estar se marca con `required`:

```csharp
var usuario = new Usuario { Correo = "ada@example.com" };
Console.WriteLine(usuario.Correo);         // ada@example.com
Console.WriteLine(usuario.Telefono is null); // True

class Usuario
{
    public required string Correo { get; init; }
    public string? Telefono { get; init; }
}
```

Olvidar `Correo` no compila.

## Error común

Callar los avisos con `!`. Cada uno es una apuesta. Resérvalo para cuando sabes algo que el
compilador no puede saber, y escribe por qué.

Sigue con los [métodos y colecciones](metodos_y_colecciones.md).
