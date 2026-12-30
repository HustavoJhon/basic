# Elegir la colección adecuada

`List` sirve para casi todo, pero con muchos datos la elección cambia un segundo por un minuto.

| Colección | Para | Buscar |
|---|---|---|
| `T[]` | tamaño fijo | por posición |
| `List<T>` | lista que crece | por posición; por valor, recorre todo |
| `Dictionary<K,V>` | encontrar por clave | inmediato |
| `HashSet<T>` | sin repetidos, «¿está?» | inmediato |
| `Queue<T>` | el primero que llega sale primero | |
| `Stack<T>` | el último que llega sale primero | |
| `PriorityQueue<T,P>` | sale el más urgente | |
| `SortedDictionary<K,V>` | claves siempre ordenadas | rápido |

## Conjuntos

```csharp
HashSet<string> vistos = ["ana", "luis"];
Console.WriteLine(vistos.Add("ana"));       // False
Console.WriteLine(vistos.Contains("luis")); // True

int[] a = [1, 2, 3, 4], b = [3, 4, 5];
Console.WriteLine(string.Join(" ", a.Intersect(b))); // 3 4
Console.WriteLine(string.Join(" ", a.Except(b)));    // 1 2
Console.WriteLine(string.Join(" ", a.Union(b)));     // 1 2 3 4 5
```

`Add` devuelve si era nuevo: sirve para descartar repetidos en una línea.

## Diccionarios

```csharp
string texto = "la casa de la colina de la bruja";
var veces = new Dictionary<string, int>();

foreach (string palabra in texto.Split(' '))
    veces[palabra] = veces.GetValueOrDefault(palabra) + 1;

Console.WriteLine(veces["la"]); // 3

if (!veces.TryGetValue("torre", out int torres))
    Console.WriteLine($"torre: {torres}"); // torre: 0
```

Leer una clave que no existe con `[]` lanza `KeyNotFoundException`. `TryGetValue` pregunta y lee de
una vez.

Para ignorar mayúsculas en las claves:
`new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase)`.

## Colas y pilas

```csharp
var tareas = new Queue<string>(["leer", "escribir"]);
tareas.Enqueue("dormir");
Console.WriteLine(tareas.Dequeue()); // leer

var historial = new Stack<string>(["inicio", "ficha"]);
Console.WriteLine(historial.Pop());  // ficha

var urgencias = new PriorityQueue<string, int>();
urgencias.Enqueue("tos", 5);
urgencias.Enqueue("infarto", 1);
Console.WriteLine(urgencias.Dequeue()); // infarto
```

En `PriorityQueue` sale antes el número **más bajo**.

## Tus objetos como clave

El diccionario necesita saber cuándo dos claves son iguales. Un `record` ya lo hace por contenido;
una clase normal, no:

```csharp
var tablero = new Dictionary<Casilla, string> { [new(1, 2)] = "torre" };
Console.WriteLine(tablero[new Casilla(1, 2)]); // torre

record Casilla(int Fila, int Columna);
```

## Qué devolver

Si quien recibe no debe cambiar la colección, dilo en el tipo:

- `IReadOnlyList<T>`: se puede leer y contar.
- `IEnumerable<T>`: solo recorrer. Ojo: puede volver a calcularse cada vez.
- `ImmutableList<T>` y `FrozenDictionary<K,V>`: no cambian nunca.

## Error común

`lista.Contains(x)` dentro de un bucle grande. Con 100 000 elementos en cada lado son miles de
millones de comparaciones. Convierte antes una de las dos en `HashSet`.

Sigue con las [clases](clases.md).
