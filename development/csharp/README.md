# C#

Lenguaje orientado a objetos y con tipos estáticos. Se ejecuta sobre .NET y se usa en
servicios web, aplicaciones de escritorio y videojuegos.

## Orden de lectura

1. [Variables y tipos](variables_y_tipos.md): números, texto, conversiones y constantes.
2. [Métodos y colecciones](metodos_y_colecciones.md): parámetros, recursividad, arreglos y listas.
3. [Clases](clases.md): propiedades, constructores, `struct` y `record`.
4. [Herencia e interfaces](herencia_e_interfaces.md): `virtual`, `override` y contratos.
5. [Excepciones](excepciones.md): `try`, `throw` y `using`.
6. [LINQ](linq.md): filtrar, ordenar y agrupar colecciones.
7. [Async y await](async_await.md): esperar sin bloquear.
8. [Una API con ASP.NET](api_aspnet.md): proyecto con una jerarquía de tareas.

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
