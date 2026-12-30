# Reconocimiento de patrones

Un patrón pregunta por la **forma** de un valor y, si encaja, saca sus partes. Sustituye a cadenas de
`if` con conversiones.

## Por tipo

```csharp
object[] cosas = [42, "hola", 3.5, null!];
foreach (object cosa in cosas)
    Console.WriteLine(Describir(cosa));

static string Describir(object? cosa) => cosa switch
{
    int n when n > 40 => $"entero grande: {n}",
    int n => $"entero: {n}",
    string { Length: 0 } => "texto vacío",
    string s => $"texto de {s.Length} letras",
    null => "nada",
    _ => cosa.GetType().Name,
};
```

```text
entero grande: 42
texto de 4 letras
Double
nada
```

El orden importa: de lo más concreto a lo más general. Si uno no puede alcanzarse nunca, no compila.

## Por propiedades

```csharp
var pedido = new Pedido(120m, new Cliente("ES", true));
Console.WriteLine(Envio(pedido)); // 0
Console.WriteLine(Envio(new Pedido(20m, new Cliente("PE", false)))); // 15

static decimal Envio(Pedido pedido) => pedido switch
{
    { Cliente.Premium: true } => 0,
    { Total: >= 100 } => 0,
    { Cliente.Pais: "ES" or "PT" } => 5,
    _ => 15,
};

record Cliente(string Pais, bool Premium);
record Pedido(decimal Total, Cliente Cliente);
```

Se lee como una tabla de reglas y cada línea se puede discutir con quien conoce el negocio.

## Varios valores a la vez

```csharp
Console.WriteLine(Jugar("piedra", "tijera")); // gana el primero
Console.WriteLine(Jugar("papel", "papel"));   // empate

static string Jugar(string a, string b) => (a, b) switch
{
    ("piedra", "tijera") or ("tijera", "papel") or ("papel", "piedra") => "gana el primero",
    _ when a == b => "empate",
    _ => "gana el segundo",
};
```

## Listas

```csharp
Console.WriteLine(Ejecutar(["sumar", "2", "3"]));  // 5
Console.WriteLine(Ejecutar(["ayuda"]));            // sumar A B
Console.WriteLine(Ejecutar(["volar", "alto"]));    // no sé hacer volar

static string Ejecutar(string[] args) => args switch
{
    ["sumar", var a, var b] when int.TryParse(a, out int x) && int.TryParse(b, out int y)
        => (x + y).ToString(),
    [] or ["ayuda"] => "sumar A B",
    [var orden, ..] => $"no sé hacer {orden}",
};
```

`..` es «lo que haya». Muy cómodo para los argumentos de un programa.

## Fuera de switch

```csharp
object dato = "  Ada ";
if (dato is string { Length: > 0 } texto)
    Console.WriteLine(texto.Trim()); // Ada

int edad = 30;
Console.WriteLine(edad is >= 18 and < 65); // True
Console.WriteLine(dato is not null);       // True
```

## Un grupo cerrado de casos

```csharp
Figura[] figuras = [new Circulo(1), new Rectangulo(2, 3)];
foreach (Figura figura in figuras)
    Console.WriteLine($"{Area(figura):F2}");

static double Area(Figura figura) => figura switch
{
    Circulo(var radio) => Math.PI * radio * radio,
    Rectangulo(var ancho, var alto) => ancho * alto,
    _ => throw new NotSupportedException(figura.GetType().Name),
};

abstract record Figura;
record Circulo(double Radio) : Figura;
record Rectangulo(double Ancho, double Alto) : Figura;
```

Los `record` se desmontan en sus partes. Si van a aparecer figuras nuevas a menudo, es mejor un
método `Area()` en cada una; si lo que crece son las **operaciones**, mejor el `switch`.

## Error común

Esconder un caso olvidado tras `_ => 0`. Lanza una excepción: es preferible un error claro que un
envío gratis por accidente.

Sigue con los [delegados y eventos](delegados_eventos.md).
