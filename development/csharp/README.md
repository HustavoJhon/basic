# C#

Lenguaje orientado a objetos y con tipos estáticos. Se ejecuta sobre .NET y se usa en
servicios web, aplicaciones de escritorio y videojuegos.

## Orden de lectura

### Variables y tipos de datos

1. [Variables, tipos y conversiones](variables_y_tipos.md): declarar valores, convertir texto en números y leer la entrada.
2. [Texto](texto.md): buscar, separar, dar formato y comparar.
3. [Nulos](nulos.md): tratar lo que puede faltar antes de que falle.

### Control de flujo

4. [Condiciones y bucles](control_de_flujo.md): decidir y repetir con if, switch, for y foreach.

### Métodos y colecciones

5. [Métodos y colecciones](metodos_y_colecciones.md): reutilizar código y trabajar con listas y diccionarios.
6. [Elegir la colección adecuada](colecciones.md): conjuntos, diccionarios, colas y pilas.

### Programación orientada a objetos

7. [Clases, propiedades y records](clases.md): modelar datos y comportamiento.
8. [Herencia e interfaces](herencia_e_interfaces.md): contratos y especialización.

### Excepciones

9. [Excepciones](excepciones.md): señalar y tratar los fallos.

### Genéricos, patrones y eventos

10. [Genéricos](genericos.md): el mismo código para muchos tipos.
11. [Reconocimiento de patrones](patrones.md): preguntar por la forma de un valor.
12. [Delegados, lambdas y eventos](delegados_eventos.md): pasar comportamiento y avisar a otros.

### LINQ

13. [Consultas con LINQ](linq.md): filtrar, agrupar y ordenar colecciones.

### Archivos y JSON

14. [Archivos y JSON](archivos_json.md): guardar datos y volver a leerlos sin sorpresas.

### Asincronía

15. [async, await y Task](async_await.md): esperar sin bloquear.

### Pruebas y bases de datos

16. [Pruebas con xUnit](pruebas_xunit.md): comprobar las reglas de forma automática.
17. [Entity Framework Core](entity_framework.md): de clases a tablas y de LINQ a SQL.

### Proyectos integradores

18. [Control de gastos en la terminal](proyecto_gastos.md): un programa completo que guarda y resume.
19. [Una API con ASP.NET](api_aspnet.md): servicio web con validación y persistencia.

## Crear y ejecutar un proyecto

```bash
dotnet new console -n MiProyecto
cd MiProyecto
dotnet run
```

| Comando | Para |
|---|---|
| `dotnet --list-sdks` | ver los SDK instalados |
| `dotnet build` | compilar sin ejecutar |
| `dotnet restore` | descargar las dependencias |
| `dotnet add package NOMBRE` | añadir un paquete de NuGet |

Los ejemplos usan .NET 10 e instrucciones de nivel superior: el código que está fuera
de las clases es el punto de entrada, así que no hace falta escribir `Main`.

## Origen

Resumen de mi repositorio [HustavoJhon/Csharp](https://github.com/HustavoJhon/Csharp),
donde están los ejercicios de cada curso y los proyectos. La mayor parte de los
fundamentos la aprendí con el curso
[Fundamentos de programación en C#](https://www.youtube.com/playlist?list=PL0bfr51v6JJEvSoAnCNYHM9b-75JQSoad)
de Nacho Cabanes.
