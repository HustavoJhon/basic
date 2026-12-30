# Proyecto: control de gastos en la terminal

Un programa completo que se usa de verdad: apunta gastos, los guarda en JSON y resume el mes. Junta
`record`, colecciones, LINQ, patrones, nulos, archivos y pruebas.

```text
dotnet run gastos.cs agregar 12,50 comida "Pan y fruta"
dotnet run gastos.cs lista
dotnet run gastos.cs resumen 2026-03
```

## El código

Guárdalo como `gastos.cs`:

```csharp
#:property PublishAot=false
using System.Globalization;
using System.Text.Json;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("es-ES");

string ruta = Environment.GetEnvironmentVariable("GASTOS")
    ?? Path.Combine(Path.GetTempPath(), $"gastos-{Guid.NewGuid()}.json");
var programa = new Programa(new Almacen(ruta), TimeProvider.System);

if (args.Length > 0)
    return programa.Ejecutar(args);

// Sin argumentos, una demostración.
programa.Ejecutar(["agregar", "12,50", "comida", "Pan y fruta"]);
programa.Ejecutar(["agregar", "30", "transporte"]);
programa.Ejecutar(["agregar", "7,50", "comida"]);
programa.Ejecutar(["agregar", "gratis", "comida"]);
programa.Ejecutar(["resumen"]);
File.Delete(ruta);
return 0;

record Gasto(DateOnly Fecha, decimal Importe, string Categoria, string? Nota);

class Almacen(string ruta)
{
    private static readonly JsonSerializerOptions Opciones =
        new(JsonSerializerDefaults.Web) { WriteIndented = true };

    public List<Gasto> Leer() =>
        File.Exists(ruta)
            ? JsonSerializer.Deserialize<List<Gasto>>(File.ReadAllText(ruta), Opciones) ?? []
            : [];

    public void Guardar(List<Gasto> gastos)
    {
        string temporal = ruta + ".tmp";
        File.WriteAllText(temporal, JsonSerializer.Serialize(gastos, Opciones));
        File.Move(temporal, ruta, overwrite: true); // nunca queda a medias
    }
}

class Programa(Almacen almacen, TimeProvider reloj)
{
    private DateOnly Hoy => DateOnly.FromDateTime(reloj.GetLocalNow().DateTime);

    /// <summary>Devuelve 0 si todo fue bien, como cualquier orden de terminal.</summary>
    public int Ejecutar(string[] args) => args switch
    {
        ["agregar", var importe, var categoria] => Agregar(importe, categoria, null),
        ["agregar", var importe, var categoria, var nota] => Agregar(importe, categoria, nota),
        ["lista"] => Lista(),
        ["resumen"] => Resumen(Hoy.Year, Hoy.Month),
        ["resumen", var mes] when DateOnly.TryParseExact(mes + "-01", "yyyy-MM-dd", out var dia)
            => Resumen(dia.Year, dia.Month),
        _ => Fallo("Uso: agregar IMPORTE CATEGORÍA [NOTA] | lista | resumen [AAAA-MM]"),
    };

    private int Agregar(string texto, string categoria, string? nota)
    {
        if (!decimal.TryParse(texto, out decimal importe) || importe <= 0)
            return Fallo($"«{texto}» no es un importe válido");

        var gastos = almacen.Leer();
        gastos.Add(new Gasto(Hoy, importe, categoria.Trim().ToLowerInvariant(), nota));
        almacen.Guardar(gastos);
        Console.WriteLine($"Apuntado: {importe:N2} € en {categoria}");
        return 0;
    }

    private int Lista()
    {
        foreach (var g in almacen.Leer().OrderByDescending(g => g.Fecha))
            Console.WriteLine($"{g.Fecha:dd/MM} {g.Importe,9:N2} €  {g.Categoria,-12} {g.Nota}");
        return 0;
    }

    private int Resumen(int anio, int mes)
    {
        var delMes = almacen.Leer()
            .Where(g => g.Fecha.Year == anio && g.Fecha.Month == mes)
            .ToList();
        if (delMes.Count == 0)
            return Fallo("No hay gastos en ese mes");

        decimal total = delMes.Sum(g => g.Importe);
        foreach (var grupo in delMes.GroupBy(g => g.Categoria)
                     .Select(g => (Nombre: g.Key, Suma: g.Sum(x => x.Importe)))
                     .OrderByDescending(g => g.Suma))
        {
            int barra = (int)Math.Round(grupo.Suma / total * 20);
            Console.WriteLine($"{grupo.Nombre,-12} {grupo.Suma,8:N2} €  {new string('█', barra)}");
        }
        Console.WriteLine($"{"total",-12} {total,8:N2} €");
        return 0;
    }

    private static int Fallo(string mensaje)
    {
        Console.Error.WriteLine(mensaje);
        return 1;
    }
}
```

```text
Apuntado: 12,50 € en comida
Apuntado: 30,00 € en transporte
Apuntado: 7,50 € en comida
«gratis» no es un importe válido
transporte      30,00 €  ████████████
comida          20,00 €  ████████
total           50,00 €
```

Para usarlo de verdad, dile dónde guardar: `export GASTOS="$HOME/gastos.json"`.

## Decisiones

- `decimal` para dinero, nunca `double`.
- `Programa` recibe el almacén y el reloj: en una prueba se le da un archivo temporal y una fecha
  fija.
- Los fallos van a `Console.Error` y el código de salida es 1, para poder usarlo en scripts.
- La lista de órdenes se lee de un vistazo en el `switch`.

## Ampliaciones

1. `borrar N`, que pida confirmación.
2. Un presupuesto por categoría que avise al superarlo.
3. Exportar a CSV para abrirlo en una hoja de cálculo.
4. Cambia `Almacen` por uno con [Entity Framework](entity_framework.md) y SQLite sin tocar
   `Programa`.
5. Escribe las [pruebas](pruebas_xunit.md) del resumen con meses vacíos y con un solo gasto.
