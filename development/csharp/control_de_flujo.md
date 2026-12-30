# Control de flujo en C#

## Decidir: if y switch

```csharp
int nota = 7;

if (nota >= 9)
    Console.WriteLine("Sobresaliente");
else if (nota >= 5)
    Console.WriteLine("Aprobado");          // Aprobado
else
    Console.WriteLine("Suspenso");

string texto = nota >= 5 ? "pasa" : "repite";
Console.WriteLine(texto);                   // pasa
```

La condición tiene que ser un `bool`. No vale `if (nota)`, como en otros lenguajes.

`&&` y `||` se detienen en cuanto conocen el resultado: en `lista != null && lista.Count > 0`, la
segunda parte no se mira si la lista es nula.

La **expresión** `switch` devuelve un valor:

```csharp
int dia = 6;
string tipo = dia switch
{
    6 or 7 => "fin de semana",
    >= 1 and <= 5 => "laborable",
    _ => throw new ArgumentOutOfRangeException(nameof(dia)),
};
Console.WriteLine(tipo); // fin de semana
```

`_` es «cualquier otro». Se prueba de arriba abajo y gana el primero que encaja.

## Repetir

| Bucle | Cuándo |
|---|---|
| `foreach` | recorrer una colección; el más usado |
| `for` | hace falta la posición |
| `while` | no se sabe cuántas veces |
| `do … while` | al menos una vez |

```csharp
string[] frutas = ["pera", "kiwi", "uva"];

foreach (string fruta in frutas)
    Console.Write(fruta + " ");
Console.WriteLine();

for (int i = frutas.Length - 1; i >= 0; i--)
    Console.Write($"{i}:{frutas[i]} ");
Console.WriteLine();

foreach (var (indice, fruta) in frutas.Index())
    Console.Write($"{indice}={fruta} ");
Console.WriteLine();

int numero = 100, pasos = 0;
while (numero > 1)
{
    numero /= 2;
    pasos++;
}
Console.WriteLine(pasos); // 6
```

```text
pera kiwi uva
2:uva 1:kiwi 0:pera
0=pera 1=kiwi 2=uva
```

## Saltar y salir

```csharp
int suma = 0;
for (int i = 1; i <= 100; i++)
{
    if (i % 2 == 0) continue; // siguiente vuelta
    if (i > 9) break;         // termina el bucle
    suma += i;
}
Console.WriteLine(suma); // 25
```

`break` solo sale del bucle más interno. Para salir de varios, mételos en un método y usa `return`.

## Salir pronto

Comprobar primero lo que no vale evita una escalera de `if` anidados:

```csharp
Console.WriteLine(Precio(null, 2)); // 0
Console.WriteLine(Precio("pan", 2)); // 2,4 (o 2.4, según el idioma del equipo)

static decimal Precio(string? producto, int cantidad)
{
    if (producto is null) return 0;
    if (cantidad <= 0) return 0;

    return 1.2m * cantidad;
}
```

## Error común

Cambiar una lista mientras se recorre: `InvalidOperationException: Collection was modified`. Usa
`lista.RemoveAll(x => …)` o recorre una copia con `foreach (var x in lista.ToList())`.

Sigue con [métodos y colecciones](metodos_y_colecciones.md).
