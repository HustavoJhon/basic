# Pruebas con xUnit

## Preparar el proyecto

```text
dotnet new sln -n Tienda
dotnet new classlib -o Tienda
dotnet new xunit -o Tienda.Tests
dotnet sln add Tienda Tienda.Tests
dotnet add Tienda.Tests reference Tienda
dotnet test
```

## El código

```csharp
// Tienda/Carrito.cs
namespace Tienda;

public class Carrito
{
    private readonly Dictionary<string, (decimal Precio, int Cantidad)> _lineas = [];

    public decimal Total => _lineas.Values.Sum(l => l.Precio * l.Cantidad);

    public void Agregar(string producto, decimal precio, int cantidad = 1)
    {
        ArgumentOutOfRangeException.ThrowIfLessThan(cantidad, 1);
        int anterior = _lineas.TryGetValue(producto, out var linea) ? linea.Cantidad : 0;
        _lineas[producto] = (precio, anterior + cantidad);
    }
}
```

## Las pruebas

```csharp
// Tienda.Tests/CarritoTests.cs
using Tienda;
using Xunit;

public class CarritoTests
{
    private readonly Carrito _carrito = new(); // uno nuevo en cada prueba

    [Fact]
    public void Vacio_cuesta_cero() => Assert.Equal(0, _carrito.Total);

    [Fact]
    public void Repetir_un_producto_suma_cantidades()
    {
        _carrito.Agregar("pan", 1.20m);
        _carrito.Agregar("pan", 1.20m, 2);

        Assert.Equal(3.60m, _carrito.Total);
    }

    [Theory]
    [InlineData(0)]
    [InlineData(-3)]
    public void Rechaza_cantidades_que_no_son_positivas(int cantidad)
    {
        Assert.Throws<ArgumentOutOfRangeException>(() => _carrito.Agregar("pan", 1m, cantidad));
        Assert.Equal(0, _carrito.Total);
    }
}
```

`[Fact]` es una prueba y `[Theory]`, una que se repite con cada `[InlineData]`. xUnit crea un objeto
nuevo para cada una: el constructor hace de preparación y no se pisan entre ellas.

## Comprobaciones

| Método | Comprueba |
|---|---|
| `Assert.Equal(esperado, real)` | igualdad; **primero lo esperado** |
| `Assert.True`, `Assert.Null` | valores concretos |
| `Assert.Single`, `Assert.Empty`, `Assert.Contains` | colecciones |
| `Assert.Throws<T>`, `await Assert.ThrowsAsync<T>` | que falle, y cómo |

## Dobles

Lo que depende del exterior se recibe por una interfaz. Un doble escrito a mano suele bastar:

```csharp
var reloj = new RelojFijo(new DateTimeOffset(2026, 12, 25, 10, 0, 0, TimeSpan.Zero));
Console.WriteLine(new Saludos(reloj).Texto()); // Feliz Navidad

class Saludos(TimeProvider reloj)
{
    public string Texto() =>
        reloj.GetUtcNow() is { Month: 12, Day: 25 } ? "Feliz Navidad" : "Hola";
}

class RelojFijo(DateTimeOffset ahora) : TimeProvider
{
    public override DateTimeOffset GetUtcNow() => ahora;
}
```

`TimeProvider` viene con .NET precisamente para esto: en producción se pasa `TimeProvider.System`.
Bibliotecas como NSubstitute crean dobles sin escribirlos.

## Una API entera

`WebApplicationFactory<Program>`, del paquete `Microsoft.AspNetCore.Mvc.Testing`, levanta tu API en
memoria y te da un `HttpClient`. Se prueba la ruta, la validación y el JSON de una vez.

## Trabajar con ellas

- `dotnet watch test` las repite al guardar.
- `dotnet test --filter Repetir` ejecuta solo las que contengan ese nombre.
- `dotnet test --collect:"XPlat Code Coverage"` mide qué líneas se ejecutan. Que una línea se
  ejecute no significa que se compruebe.

## Error común

`async void` en una prueba: termina antes que el trabajo y siempre pasa. Devuelve `async Task`.

Sigue con [Entity Framework](entity_framework.md).
