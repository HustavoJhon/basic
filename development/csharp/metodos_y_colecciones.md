# Métodos y colecciones en C#

## Métodos

Un método indica el tipo que devuelve, o `void` si no devuelve nada.

```csharp
Console.WriteLine(Sumar(2, 3));   // 5
Saludar("Ada");                   // Hola, Ada

static int Sumar(int a, int b) => a + b;

static void Saludar(string nombre)
{
    Console.WriteLine($"Hola, {nombre}");
}
```

### Valores por defecto y argumentos con nombre

```csharp
DibujarLinea(20, '=');
DibujarLinea(10);                             // usa '-'
DibujarLinea(letra: '*', repeticiones: 15);   // en otro orden

static void DibujarLinea(int repeticiones, char letra = '-') =>
    Console.WriteLine(new string(letra, repeticiones));
```

### Por valor, ref y out

Por defecto el método recibe una copia. Con `ref` trabaja sobre la variable original;
con `out` se compromete a darle un valor.

```csharp
int n = 5;
Duplicar(ref n);
Console.WriteLine(n);   // 10

Extremos([3, 5, -1, 12], out int menor, out int mayor);
Console.WriteLine($"{menor} {mayor}");   // -1 12

static void Duplicar(ref int x) => x *= 2;

static void Extremos(int[] numeros, out int menor, out int mayor)
{
    menor = mayor = numeros[0];
    foreach (int numero in numeros)
    {
        if (numero < menor) menor = numero;
        if (numero > mayor) mayor = numero;
    }
}
```

Para devolver varios valores suele ser más claro una tupla:

```csharp
var (menor, mayor) = Extremos([3, 5, -1, 12]);
Console.WriteLine($"{menor} {mayor}");   // -1 12

static (int Menor, int Mayor) Extremos(int[] numeros) => (numeros.Min(), numeros.Max());
```

### Recursividad

Un método que se llama a sí mismo con un problema más pequeño. El **caso base** detiene
las llamadas.

```csharp
Console.WriteLine(Factorial(6));                   // 720
Console.WriteLine(EsPalindromo("anitalavalatina")); // True

static int Factorial(int n) => n <= 1 ? 1 : n * Factorial(n - 1);

static bool EsPalindromo(string texto)
{
    if (texto.Length <= 1) return true;            // caso base
    if (texto[0] != texto[^1]) return false;
    return EsPalindromo(texto[1..^1]);             // caso general
}
```

Si se puede resolver igual con un `for`, el bucle suele ser más rápido y gasta menos
memoria.

## Arreglos

Tienen un tamaño fijo y se cuentan desde 0.

```csharp
int[] diasPorMes = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
Console.WriteLine(diasPorMes.Length);   // 12
Console.WriteLine(diasPorMes[1]);       // 28

int[,] tablero = new int[3, 3];         // bidimensional
tablero[1, 2] = 7;
Console.WriteLine(tablero.Length);      // 9

int[] numeros = [3, 1, 2];
Array.Sort(numeros);
Console.WriteLine(string.Join(", ", numeros));   // 1, 2, 3
```

Acceder a una posición que no existe lanza `IndexOutOfRangeException`.

## List y Dictionary

`List<T>` crece según haga falta. `Dictionary<K, V>` busca un valor por su clave.

```csharp
var frutas = new List<string> { "pera", "uva" };
frutas.Add("kiwi");
frutas.Remove("uva");
foreach (string fruta in frutas)
    Console.WriteLine(fruta);   // pera, kiwi

var edades = new Dictionary<string, int> { ["Ada"] = 36 };
edades["Luis"] = 25;
if (edades.TryGetValue("Ada", out int edad))
    Console.WriteLine(edad);    // 36
```

`edades["Ana"]` lanza `KeyNotFoundException` si la clave no existe; `TryGetValue`
devuelve `false`.

| Necesito | Uso |
|---|---|
| un tamaño fijo | arreglo |
| añadir y quitar | `List<T>` |
| buscar por clave | `Dictionary<K, V>` |
| evitar repetidos | `HashSet<T>` |

Sigue con [clases](clases.md).
