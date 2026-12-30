# Genéricos en C#

Un genérico deja un tipo sin decidir: `List<T>` es una lista de lo que tú digas. Escribes el código
una vez y el compilador lo comprueba con cada tipo.

```csharp
Console.WriteLine(Ultimo([1, 2, 3]));      // 3
Console.WriteLine(Ultimo(["a", "b"]));     // b

static T Ultimo<T>(IReadOnlyList<T> lista)
{
    if (lista.Count == 0)
        throw new InvalidOperationException("Lista vacía");
    return lista[^1];
}
```

No hace falta escribir `Ultimo<int>`: lo deduce del argumento.

## Una clase genérica

```csharp
var cache = new Cache<string, int>(capacidad: 2);
cache.Guardar("a", 1);
cache.Guardar("b", 2);
cache.Guardar("c", 3); // sale la más antigua
Console.WriteLine(cache.Buscar("a", out _));          // False
Console.WriteLine(cache.Buscar("c", out int valor));  // True
Console.WriteLine(valor);                             // 3

class Cache<TClave, TValor>(int capacidad) where TClave : notnull
{
    private readonly Dictionary<TClave, TValor> _datos = [];
    private readonly Queue<TClave> _orden = [];

    public void Guardar(TClave clave, TValor valor)
    {
        if (!_datos.ContainsKey(clave))
        {
            if (_datos.Count == capacidad)
                _datos.Remove(_orden.Dequeue());
            _orden.Enqueue(clave);
        }
        _datos[clave] = valor;
    }

    public bool Buscar(TClave clave, out TValor? valor) => _datos.TryGetValue(clave, out valor);
}
```

## Restricciones

Con un `T` cualquiera casi no se puede hacer nada. `where` exige condiciones y a cambio permite usar
lo que garantizan:

| Restricción | `T` debe |
|---|---|
| `where T : IComparable<T>` | cumplir esa interfaz |
| `where T : class` / `struct` | ser referencia / valor |
| `where T : notnull` | no admitir nulos |
| `where T : new()` | tener un constructor sin argumentos |
| `where T : Animal` | heredar de `Animal` |

```csharp
Console.WriteLine(Mayor(3, 9));            // 9
Console.WriteLine(Mayor("pera", "manzana")); // pera

static T Mayor<T>(T a, T b) where T : IComparable<T>
    => a.CompareTo(b) >= 0 ? a : b;
```

## Sumar cualquier número

```csharp
using System.Numerics;

Console.WriteLine(Sumar([1, 2, 3]));   // 6
Console.WriteLine(Sumar([0.5m, 1m]));  // 1,5 (o 1.5, según el idioma del equipo)

static T Sumar<T>(IEnumerable<T> valores) where T : INumber<T>
{
    T total = T.Zero;
    foreach (T valor in valores)
        total += valor;
    return total;
}
```

## Resultado o error

Un uso muy práctico: devolver un valor **o** el motivo del fallo, sin excepciones.

```csharp
foreach (string texto in new[] { "36", "abc" })
    Console.WriteLine(Leer(texto) is { Bien: true } r ? $"vale {r.Valor}" : "no es un número");

static Resultado<int> Leer(string texto) =>
    int.TryParse(texto, out int n) ? Resultado<int>.Ok(n) : Resultado<int>.Fallo("no es un número");

record Resultado<T>(bool Bien, T? Valor, string? Error)
{
    public static Resultado<T> Ok(T valor) => new(true, valor, null);
    public static Resultado<T> Fallo(string error) => new(false, default, error);
}
```

```text
vale 36
no es un número
```

## Por qué una lista de gatos no es una de animales

`List<Animal> x = new List<Gato>()` no compila: por `x` podrías meter un perro. Con
`IEnumerable<Animal>` sí, porque solo se lee. A eso se le llama **covarianza**.

## Error común

Hacer genérico lo que solo se usa con un tipo. Espera a tener el segundo caso real.

Sigue con el [reconocimiento de patrones](patrones.md).
