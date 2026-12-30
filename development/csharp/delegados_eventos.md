# Delegados, lambdas y eventos

Un **delegado** es una variable que guarda un método. Permite pasar comportamiento como si fuera un
dato.

```csharp
Func<int, int, int> sumar = (a, b) => a + b;
Action<string> mostrar = texto => Console.WriteLine($"> {texto}");
Predicate<int> esPar = n => n % 2 == 0;

Console.WriteLine(sumar(2, 3));  // 5
mostrar("hola");
Console.WriteLine(esPar(7));     // False
```

| Tipo | Forma |
|---|---|
| `Func<A, B, R>` | recibe A y B, devuelve R (el último siempre es el resultado) |
| `Action<A>` | recibe A, no devuelve nada |
| `Predicate<T>` | recibe T, devuelve `bool` |

## Recibir un método

```csharp
Console.WriteLine(Repetir(3, i => i * i)); // 0 1 4
Console.WriteLine(Repetir(3, Doble));      // 0 2 4

static string Repetir(int veces, Func<int, int> calcular) =>
    string.Join(" ", Enumerable.Range(0, veces).Select(calcular));

static int Doble(int n) => n * 2;
```

LINQ está hecho así: `Where` y `Select` reciben funciones.

## Una lambda recuerda

```csharp
var contar = CrearContador();
contar();
Console.WriteLine(contar()); // 2

static Func<int> CrearContador()
{
    int total = 0;
    return () => ++total; // «total» sigue vivo
}
```

Guarda la **variable**, no su valor. En un `for`, todas las lambdas comparten la misma `i`:

```csharp
var acciones = new List<Func<int>>();
for (int i = 0; i < 3; i++)
{
    int copia = i;
    acciones.Add(() => copia);
}
Console.WriteLine(string.Join(" ", acciones.Select(a => a()))); // 0 1 2
```

Sin `copia` saldría `3 3 3`. En `foreach` no pasa: cada vuelta tiene su propia variable.

## Eventos

Un **evento** avisa a quien se haya apuntado, sin saber quién es:

```csharp
var sensor = new Sensor();
sensor.Superado += (_, grados) => Console.WriteLine($"Aviso: {grados} °C");
sensor.Superado += Registrar;

sensor.Medir(20);
sensor.Medir(35);
sensor.Superado -= Registrar;
sensor.Medir(40);

static void Registrar(object? origen, int grados) => Console.WriteLine($"registro {grados}");

class Sensor
{
    public event EventHandler<int>? Superado;

    public void Medir(int grados)
    {
        if (grados > 30)
            Superado?.Invoke(this, grados);
    }
}
```

```text
Aviso: 35 °C
registro 35
Aviso: 40 °C
```

- `?.Invoke` porque, si nadie se ha apuntado, el evento es nulo.
- `event` impide que alguien de fuera lo lance o borre a los demás: solo puede apuntarse (`+=`) y
  quitarse (`-=`).

## Error común

No quitarse. Mientras el sensor viva, mantiene vivo a todo el que esté apuntado: es la fuga de
memoria típica en programas de escritorio. Y con una lambda **no hay forma de quitarse**, porque
escribir otra igual crea una distinta: guarda la función en una variable.

Sigue con [archivos y JSON](archivos_json.md).
