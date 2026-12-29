# Consultas con LINQ en C#

LINQ añade a las colecciones métodos para filtrar, transformar y resumir. Se dice qué
se quiere, sin escribir el bucle.

```csharp
int[] numeros = [5, 2, 8, 1, 4];

var pares = numeros
    .Where(n => n % 2 == 0)
    .OrderBy(n => n)
    .Select(n => n * 10);

Console.WriteLine(string.Join(", ", pares));   // 20, 40, 80
```

`n => n % 2 == 0` es una **lambda**: una función escrita en el momento.

## Métodos habituales

| Método | Resultado |
|---|---|
| `Where` | los que cumplen la condición |
| `Select` | cada elemento transformado |
| `OrderBy`, `ThenBy` | ordenados; con `Descending`, al revés |
| `First`, `FirstOrDefault` | el primero |
| `Any`, `All` | si alguno o todos cumplen |
| `Count`, `Sum`, `Min`, `Max`, `Average` | un resumen |
| `GroupBy` | grupos con la misma clave |
| `ToList`, `ToArray`, `ToDictionary` | una colección nueva |

## Un ejemplo con tareas

```csharp
List<Tarea> tareas =
[
    new(1, null, "Análisis", new(2024, 1, 1)),
    new(2, 1, "Entrevistas", new(2024, 1, 10)),
    new(3, 1, "Informe", new(2024, 1, 5)),
];

Tarea? principal = tareas.FirstOrDefault(t => t.Padre == null);
Console.WriteLine(principal?.Titulo);   // Análisis

var hijas = tareas.Where(t => t.Padre == 1).OrderBy(t => t.Inicio);
Console.WriteLine(string.Join(", ", hijas.Select(t => t.Titulo)));   // Informe, Entrevistas

Dictionary<int, Tarea> porId = tareas.ToDictionary(t => t.Id);
Console.WriteLine(porId[3].Titulo);     // Informe

foreach (var grupo in tareas.GroupBy(t => t.Padre))
    Console.WriteLine($"Padre {grupo.Key?.ToString() ?? "ninguno"}: {grupo.Count()}");
// Padre ninguno: 1
// Padre 1: 2

record Tarea(int Id, int? Padre, string Titulo, DateOnly Inicio);
```

## Tres detalles que conviene saber

**No encontrar nada.** `First` lanza `InvalidOperationException`; `FirstOrDefault`
devuelve `null` en las clases, y hay que comprobarlo antes de usar el resultado.
`Min` y `Max` también fallan con una colección vacía de números.

**Ejecución diferida.** La consulta no se calcula al escribirla, sino al recorrerla. Con
`ToList()` se guarda el resultado en ese momento.

```csharp
var numeros = new List<int> { 1, 2 };
var consulta = numeros.Where(n => n > 0);
var guardada = consulta.ToList();
numeros.Add(3);
Console.WriteLine(consulta.Count());   // 3
Console.WriteLine(guardada.Count);     // 2
```

**Buscar muchas veces.** `FirstOrDefault` recorre la lista en cada llamada. Dentro de un
bucle es mejor crear antes un diccionario con `ToDictionary`.

Sigue con [async y await](async_await.md).
