# Una API con ASP.NET

Proyecto: un servicio que recibe una lista plana de tareas y la devuelve como un árbol,
como en un diagrama de Gantt. Reúne clases, diccionarios, recursividad y LINQ. La idea
sale de mi proyecto
[GanttOrganizer](https://github.com/HustavoJhon/Csharp/tree/main/projects/GanttOrganizer).

## Qué tiene que hacer

1. Una tarea con `padre` en `null` es principal; las demás cuelgan de su padre.
2. Si una hija empieza antes o termina después que su padre, el padre se amplía.
3. Cada nivel se ordena por fecha de inicio y de fin.
4. Los datos que no se pueden organizar se rechazan con un mensaje claro.

## Crear el proyecto

```bash
dotnet new webapi -n TareasApi --use-controllers
cd TareasApi
dotnet run
```

## Los modelos

La entrada y la salida son tipos distintos: lo que se recibe no tiene hijas.

```csharp
public record TareaRequest(
    int Id, int? Padre, string Titulo, DateOnly FechaInicio, DateOnly FechaFin);

public class TareaResponse
{
    public int Id { get; init; }
    public string Titulo { get; init; } = "";
    public DateOnly FechaInicio { get; set; }
    public DateOnly FechaFin { get; set; }
    public List<TareaResponse> Hijas { get; set; } = [];
}
```

## La lógica, en un servicio

Separada del controlador se puede probar sin arrancar el servidor.

```csharp
public class OrganizadorTareas
{
    public List<TareaResponse> Organizar(List<TareaRequest> tareas)
    {
        if (tareas.DistinctBy(t => t.Id).Count() != tareas.Count)
            throw new ArgumentException("Hay tareas con el mismo id");

        var nodos = tareas.ToDictionary(t => t.Id, t => new TareaResponse
        {
            Id = t.Id,
            Titulo = t.Titulo,
            FechaInicio = t.FechaInicio,
            FechaFin = t.FechaFin,
        });

        var principales = new List<TareaResponse>();
        foreach (var tarea in tareas)
        {
            if (tarea.Padre is not int idPadre)
                principales.Add(nodos[tarea.Id]);
            else if (nodos.TryGetValue(idPadre, out var padre))
                padre.Hijas.Add(nodos[tarea.Id]);
            else
                throw new ArgumentException($"La tarea {tarea.Id} tiene un padre que no existe");
        }

        // Lo que no se alcanza desde una tarea principal forma un ciclo.
        if (principales.Sum(Contar) != tareas.Count)
            throw new ArgumentException("Hay tareas que dependen de sí mismas");

        principales.ForEach(AjustarFechas);
        return Ordenar(principales);
    }

    private static int Contar(TareaResponse tarea) => 1 + tarea.Hijas.Sum(Contar);

    private static void AjustarFechas(TareaResponse tarea)
    {
        foreach (var hija in tarea.Hijas)
        {
            AjustarFechas(hija);   // primero las hijas: su cambio puede afectar al padre
            if (hija.FechaInicio < tarea.FechaInicio) tarea.FechaInicio = hija.FechaInicio;
            if (hija.FechaFin > tarea.FechaFin) tarea.FechaFin = hija.FechaFin;
        }
        tarea.Hijas = Ordenar(tarea.Hijas);
    }

    private static List<TareaResponse> Ordenar(List<TareaResponse> tareas) =>
        tareas.OrderBy(t => t.FechaInicio).ThenBy(t => t.FechaFin).ToList();
}
```

El diccionario encuentra a cada padre al momento, sin recorrer la lista por cada tarea.

## El controlador

Recibe la petición, llama al servicio y elige el código de respuesta.

```csharp
using Microsoft.AspNetCore.Mvc;

[ApiController]
[Route("api/[controller]")]
public class TareasController(OrganizadorTareas organizador) : ControllerBase
{
    [HttpPost]
    public ActionResult<List<TareaResponse>> Organizar(List<TareaRequest> tareas)
    {
        try
        {
            return organizador.Organizar(tareas);
        }
        catch (ArgumentException error)
        {
            return BadRequest(error.Message);
        }
    }
}
```

`[ApiController]` responde con un 400 si el JSON no tiene el formato esperado.

## Inyección de dependencias

El controlador no crea el servicio: lo pide en su constructor y ASP.NET se lo entrega.
Para eso hay que registrarlo.

```csharp
var builder = WebApplication.CreateBuilder(args);
builder.Services.AddControllers();
builder.Services.AddScoped<OrganizadorTareas>();

var app = builder.Build();
app.MapControllers();
app.Run();
```

| Registro | Se crea |
|---|---|
| `AddSingleton` | uno para toda la aplicación |
| `AddScoped` | uno por petición |
| `AddTransient` | uno cada vez que se pide |

## Probarla

El puerto aparece en la terminal al ejecutar `dotnet run`.

```bash
curl -X POST http://localhost:5000/api/tareas \
  -H 'Content-Type: application/json' \
  -d '[
    {"id": 1, "padre": null, "titulo": "Primera", "fechaInicio": "2024-01-10", "fechaFin": "2024-02-03"},
    {"id": 3, "padre": 1, "titulo": "Tercera", "fechaInicio": "2024-01-24", "fechaFin": "2024-02-01"},
    {"id": 4, "padre": 3, "titulo": "Cuarta", "fechaInicio": "2024-01-01", "fechaFin": "2024-02-01"}
  ]'
```

La tarea 4 empieza el 1 de enero, así que adelanta el inicio de la 3 y también el de la 1.

## Siguientes pasos

- Aceptar el JSON como archivo con `IFormFile` y `await`.
- Guardar las tareas en una base de datos con Entity Framework Core.
- Exportar el resultado a Excel.
- Probar `OrganizadorTareas` con listas vacías, padres inexistentes y ciclos.

Para diseñar las rutas y los códigos de respuesta, consulta
[diseño REST](../api/diseno_rest.md).
