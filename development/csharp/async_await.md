# Async y await en C#

Leer un archivo, consultar una base de datos o llamar a otro servicio es, sobre todo,
esperar. Con `await` el hilo queda libre mientras tanto y puede atender otra cosa.

```csharp
string texto = await LeerAsync();
Console.WriteLine(texto);   // contenido

static async Task<string> LeerAsync()
{
    await Task.Delay(100);   // simula una espera
    return "contenido";
}
```

- `Task` representa un trabajo en marcha; `Task<T>`, uno que dará un valor.
- `await` espera su resultado sin bloquear el hilo.
- Un método que usa `await` se marca `async`, y su nombre termina en `Async`.

## Leer un archivo

```csharp
string ruta = Path.GetTempFileName();
await File.WriteAllTextAsync(ruta, "hola");

using var lector = new StreamReader(ruta);
string contenido = await lector.ReadToEndAsync();
Console.WriteLine(contenido.Length);   // 4
```

## Varias esperas a la vez

Si las tareas no dependen unas de otras, se inician todas y se espera al conjunto. El
total es lo que tarde la más lenta, no la suma.

```csharp
Task<int> a = ConsultarAsync(1);
Task<int> b = ConsultarAsync(2);
int[] resultados = await Task.WhenAll(a, b);
Console.WriteLine(string.Join(", ", resultados));   // 10, 20

static async Task<int> ConsultarAsync(int id)
{
    await Task.Delay(200);
    return id * 10;
}
```

## Cancelar

Un `CancellationToken` avisa de que el resultado ya no interesa.

```csharp
using var cancelacion = new CancellationTokenSource(TimeSpan.FromMilliseconds(100));
try
{
    await Task.Delay(5000, cancelacion.Token);
}
catch (OperationCanceledException)
{
    Console.WriteLine("Cancelado");   // Cancelado
}
```

## Errores comunes

- Usar `.Result` o `.Wait()`: bloquea el hilo y puede dejar el programa parado.
- Escribir `async void`: no se puede esperar ni capturar su error. Solo para eventos.
- Olvidar `await`: el programa sigue sin esperar el resultado.
- Usarlo para cálculos largos: `await` ayuda a esperar, no hace el cálculo más rápido.

Sigue con [una API con ASP.NET](api_aspnet.md).
