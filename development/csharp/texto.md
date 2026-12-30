# Texto en C#

Un `string` **no cambia nunca**. Cada método devuelve uno nuevo:

```csharp
string nombre = "ada";
nombre.ToUpper();
Console.WriteLine(nombre);           // ada
nombre = nombre.ToUpper();
Console.WriteLine(nombre);           // ADA
```

## Lo que más se usa

```csharp
string linea = "  pan;leche;té  ";
string[] partes = linea.Trim().Split(';');

Console.WriteLine(partes.Length);                       // 3
Console.WriteLine(string.Join(", ", partes));           // pan, leche, té
Console.WriteLine("factura.pdf".EndsWith(".pdf"));      // True
Console.WriteLine("a-b-c".Replace("-", ""));            // abc
Console.WriteLine("2026-03"[..4]);                      // 2026
Console.WriteLine("7".PadLeft(3, '0'));                 // 007
Console.WriteLine(string.IsNullOrWhiteSpace("   "));    // True
```

`[..4]` son los cuatro primeros y `[^2..]`, los dos últimos.

## Interpolación y formato

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("es-ES");
decimal precio = 1234.5m;
var fecha = new DateOnly(2026, 3, 9);

Console.WriteLine($"{precio:N2}");              // 1.234,50
Console.WriteLine($"{0.256:P0}");               // 26 %
Console.WriteLine($"{fecha:dd/MM/yyyy}");       // 09/03/2026
Console.WriteLine($"[{"izq",-6}][{42,6}]");     // [izq   ][    42]

string json = $$"""
    {
      "precio": {{precio.ToString(CultureInfo.InvariantCulture)}}
    }
    """;
Console.WriteLine(json);
```

Las **tres comillas** permiten escribir comillas y saltos de línea sin barras. Con `$$`, las
variables van entre dobles llaves y las sueltas se quedan tal cual.

## La cultura cambia el resultado

`(1.5).ToString()` da `1,5` en un equipo en español y `1.5` en uno en inglés. Regla:

- Para **personas**, la cultura del usuario.
- Para **máquinas** (archivos, JSON, URL), `CultureInfo.InvariantCulture`, también al leer con
  `Parse`.

## Comparar

```csharp
Console.WriteLine("Ana" == "ana"); // False
Console.WriteLine("Ana".Equals("ana", StringComparison.OrdinalIgnoreCase)); // True
Console.WriteLine("camión".Contains("MIÓN", StringComparison.OrdinalIgnoreCase)); // True
```

`Ordinal` compara letra a letra, sin reglas de idioma. Es lo correcto para nombres de archivo,
claves y códigos. No uses `ToLower()` solo para comparar.

## Construir textos largos

Unir con `+` dentro de un bucle copia todo el texto en cada vuelta. `StringBuilder` lo evita:

```csharp
using System.Text;

var texto = new StringBuilder();
for (int i = 1; i <= 5; i++)
    texto.Append(i).Append(' ');
Console.WriteLine(texto.ToString().TrimEnd()); // 1 2 3 4 5
```

Para unas pocas piezas, la interpolación es más clara e igual de buena.

## Expresiones regulares

```csharp
using System.Text.RegularExpressions;

Match encontrado = Regex.Match("Pedido A-1042 listo", @"([A-Z])-(\d+)");
Console.WriteLine(encontrado.Success);         // True
Console.WriteLine(encontrado.Groups[2].Value); // 1042
```

`@"…"` evita duplicar las barras.

## Error común

`"👍".Length` es 2: `Length` cuenta piezas internas de UTF-16, no lo que ve una persona. Para
recortar un texto que escribió alguien, usa `StringInfo`.

Sigue con el [control de flujo](control_de_flujo.md).
