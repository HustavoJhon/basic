# Variables y tipos en C#

Cada variable tiene un tipo que no cambia. Con `var` lo deduce el compilador a partir
del valor inicial.

```csharp
int edad = 36;
double altura = 1.65;
decimal precio = 19.90m;
bool activa = true;
char inicial = 'A';
string nombre = "Ada";
var ciudad = "Londres";   // string

Console.WriteLine($"{nombre} tiene {edad} años");
```

## Números enteros

| Tipo | Bytes | Rango |
|---|---|---|
| `byte` | 1 | 0 a 255 |
| `short` | 2 | −32 768 a 32 767 |
| `int` | 4 | unos ±2 100 millones |
| `long` | 8 | unos ±9 × 10¹⁸ |

`sbyte`, `ushort`, `uint` y `ulong` son las variantes con o sin signo. Usa `int` salvo
que necesites otro rango. Si un cálculo lo supera, el valor da la vuelta sin avisar;
con `checked` lanza una excepción.

```csharp
int maximo = int.MaxValue;
int siguiente = maximo;
siguiente++;
Console.WriteLine(siguiente);   // -2147483648
```

## Números con decimales

| Tipo | Cifras | Para |
|---|---|---|
| `float` | 6–9 | gráficos y videojuegos |
| `double` | 15–17 | cálculos generales |
| `decimal` | 28–29 | dinero |

```csharp
Console.WriteLine(0.1 + 0.2 == 0.3);      // False
Console.WriteLine(0.1m + 0.2m == 0.3m);   // True
Console.WriteLine(7 / 2);                 // 3, división entera
Console.WriteLine(7 / 2.0 == 3.5);        // True
```

## Conversiones

```csharp
double n = 912.75;
Console.WriteLine((int)n);               // 912, descarta los decimales
Console.WriteLine(Convert.ToInt32(n));   // 913, redondea

int edad = int.Parse("36");              // FormatException si no es un número
if (int.TryParse("hola", out int valor))
    Console.WriteLine(valor);
else
    Console.WriteLine("No es un número");

Console.WriteLine(Convert.ToString(10, 2));      // 1010
Console.WriteLine(255.ToString("X"));            // FF
Console.WriteLine(Convert.ToInt32("1010", 2));   // 10
```

Con datos escritos por una persona usa `TryParse`: no lanza excepciones.

## Texto

```csharp
string texto = "ejemplo de texto";
Console.WriteLine(texto.Length);             // 16
Console.WriteLine(texto.ToUpper());          // EJEMPLO DE TEXTO
Console.WriteLine(texto.Contains("de"));     // True
Console.WriteLine(texto.IndexOf("de"));      // 8, o -1 si no está
Console.WriteLine(texto.Substring(8, 2));    // de
Console.WriteLine(texto[^5..]);              // texto
Console.WriteLine(texto.Replace("e", "3"));  // 3j3mplo d3 t3xto
```

Un `string` no se puede modificar: cada método devuelve otro. Para muchos cambios
seguidos, `StringBuilder` evita crear una copia cada vez.

```csharp
using System.Text;

var texto = new StringBuilder("Hola");
texto[1] = 'a';
texto.Append('!');
Console.WriteLine(texto);   // Hala!
```

## Constantes y enumeraciones

Una constante da nombre a un valor fijo; una enumeración, a un grupo de opciones.

```csharp
const int IntentosMaximos = 5;
Opcion opcion = Opcion.Cargar;

Console.WriteLine(IntentosMaximos);   // 5
Console.WriteLine(opcion);            // Cargar
Console.WriteLine((int)opcion);       // 1

enum Opcion { Jugar, Cargar, Salir }
```

Sigue con [métodos y colecciones](metodos_y_colecciones.md).
