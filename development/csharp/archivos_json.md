# Archivos y JSON en C#

## Leer y escribir

```csharp
string carpeta = Directory.CreateTempSubdirectory("notas").FullName;
string ruta = Path.Combine(carpeta, "lista.txt");

await File.WriteAllTextAsync(ruta, "pan\nleche\n");
await File.AppendAllTextAsync(ruta, "té\n");

string[] lineas = await File.ReadAllLinesAsync(ruta);
Console.WriteLine(lineas.Length);                  // 3
Console.WriteLine(Path.GetFileName(ruta));         // lista.txt
Console.WriteLine(Path.GetExtension(ruta));        // .txt
Console.WriteLine(File.Exists(ruta + ".bak"));     // False

Directory.Delete(carpeta, recursive: true);
```

`Path.Combine` pone el separador correcto en cada sistema. No unas rutas con `+ "\\"`.

`ReadAllLines` carga todo. Para un archivo enorme, `await foreach (string linea in
File.ReadLinesAsync(ruta))` va de una en una.

## JSON

```csharp
using System.Text.Json;

var opciones = new JsonSerializerOptions(JsonSerializerDefaults.Web) { WriteIndented = true };
var libro = new Libro("Rayuela", 600, new DateOnly(1963, 6, 28));

string json = JsonSerializer.Serialize(libro, opciones);
Console.WriteLine(json);

Libro leido = JsonSerializer.Deserialize<Libro>(json, opciones)!;
Console.WriteLine(leido == libro); // True

record Libro(string Titulo, int Paginas, DateOnly Publicado);
```

```text
{
  "titulo": "Rayuela",
  "paginas": 600,
  "publicado": "1963-06-28"
}
```

`JsonSerializerDefaults.Web` usa `titulo` en vez de `Titulo` y no distingue mayúsculas al leer.
**Crea las opciones una vez** y reutilízalas: prepararlas es caro.

## Ajustes

```csharp
using System.Text.Json;
using System.Text.Json.Serialization;

var usuario = new Usuario { Nombre = "Ada", Clave = "secreta", Rol = Rol.Admin };
Console.WriteLine(JsonSerializer.Serialize(usuario)); // {"nombre":"Ada","Rol":"Admin"}

[JsonConverter(typeof(JsonStringEnumConverter<Rol>))]
enum Rol { Lector, Admin }

class Usuario
{
    [JsonPropertyName("nombre")]
    public required string Nombre { get; init; }

    [JsonIgnore]
    public string? Clave { get; init; }

    public Rol Rol { get; init; }
}
```

Sin el conversor, un `enum` se escribe como un número: difícil de leer y peligroso si cambia el
orden.

## Cuando viene mal

```csharp
using System.Text.Json;

foreach (string texto in new[] { "{roto", """{"Edad":"mucha"}""", """{"Otra":1}""" })
{
    try
    {
        var persona = JsonSerializer.Deserialize<Persona>(texto);
        Console.WriteLine($"leída: {persona!.Edad}");
    }
    catch (JsonException error)
    {
        Console.WriteLine($"mal en {error.Path}");
    }
}

record Persona(int Edad);
```

```text
mal en $
mal en $.Edad
leída: 0
```

Mira el último: **un campo que falta no da error**, se queda en 0. Márcalo con `required` o
`[JsonRequired]` si es obligatorio.

## Guardar sin romper

Si el programa se corta a mitad de escribir, el archivo queda a medias. Escribe en uno temporal y
cámbialo de nombre:

```csharp
string ruta = Path.Combine(Path.GetTempPath(), $"datos-{Guid.NewGuid()}.json");
string temporal = ruta + ".tmp";
File.WriteAllText(temporal, "[1,2,3]");
File.Move(temporal, ruta, overwrite: true);
Console.WriteLine(File.ReadAllText(ruta)); // [1,2,3]
File.Delete(ruta);
```

## Error común

Rutas relativas: `"datos.json"` se busca donde se ejecuta el programa, no donde está el código. Para
algo que acompaña al programa, `Path.Combine(AppContext.BaseDirectory, "datos.json")`; para datos del
usuario, `Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData)`.

Sigue con las [pruebas](pruebas_xunit.md).
