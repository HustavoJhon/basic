# Bases de datos con Entity Framework Core

EF Core convierte tus clases en tablas y tus consultas LINQ en SQL. Este programa funciona tal cual,
con SQLite en memoria. Guárdalo como `libros.cs` y ejecuta `dotnet run libros.cs`:

```csharp
#:package Microsoft.EntityFrameworkCore.Sqlite@10.0.0
#:property PublishAot=false
using Microsoft.Data.Sqlite;
using Microsoft.EntityFrameworkCore;

using var conexion = new SqliteConnection("Data Source=:memory:");
conexion.Open(); // mientras siga abierta, los datos existen
var opciones = new DbContextOptionsBuilder<Biblioteca>().UseSqlite(conexion).Options;

using (var bd = new Biblioteca(opciones))
{
    bd.Database.EnsureCreated();
    bd.Autores.Add(new Autor
    {
        Nombre = "Cortázar",
        Libros = [new Libro { Titulo = "Rayuela", Paginas = 600 },
                  new Libro { Titulo = "Bestiario", Paginas = 165 }],
    });
    bd.SaveChanges(); // guarda el autor y sus libros en una transacción
}

using (var bd = new Biblioteca(opciones))
{
    var largos = await bd.Libros
        .Where(l => l.Paginas > 200)
        .OrderBy(l => l.Titulo)
        .Select(l => new { l.Titulo, Autor = l.Autor!.Nombre })
        .ToListAsync();
    Console.WriteLine(largos[0]); // { Titulo = Rayuela, Autor = Cortázar }

    var libro = await bd.Libros.SingleAsync(l => l.Titulo == "Bestiario");
    libro.Paginas = 170;     // EF lo está vigilando
    await bd.SaveChangesAsync();
    Console.WriteLine(await bd.Libros.SumAsync(l => l.Paginas)); // 770

    var autor = await bd.Autores.Include(a => a.Libros).FirstAsync();
    Console.WriteLine(autor.Libros.Count); // 2
}

class Biblioteca(DbContextOptions<Biblioteca> opciones) : DbContext(opciones)
{
    public DbSet<Autor> Autores => Set<Autor>();
    public DbSet<Libro> Libros => Set<Libro>();

    protected override void OnModelCreating(ModelBuilder modelo)
    {
        modelo.Entity<Libro>().Property(l => l.Titulo).HasMaxLength(200);
        modelo.Entity<Libro>().HasIndex(l => l.Titulo);
    }
}

class Autor
{
    public int Id { get; set; }
    public required string Nombre { get; set; }
    public List<Libro> Libros { get; set; } = [];
}

class Libro
{
    public int Id { get; set; }
    public required string Titulo { get; set; }
    public int Paginas { get; set; }
    public int AutorId { get; set; }
    public Autor? Autor { get; set; }
}
```

Por **convención**, `Id` es la clave primaria y `AutorId`, la foránea.

## El contexto

`DbContext` es una sesión de trabajo corta: una por petición web. Vigila lo que ha leído y, al llamar
a `SaveChanges`, escribe solo lo que cambió. **No se comparte entre hilos.**

Para leer sin modificar, `AsNoTracking()` ahorra memoria y tiempo.

## La consulta no se ejecuta hasta el final

`Where` y `OrderBy` van construyendo el SQL. Se envía con `ToListAsync`, `FirstAsync`, `CountAsync`
o al recorrerla. Un `ToList()` **antes** del `Where` trae la tabla entera y filtra en tu memoria.

`consulta.ToQueryString()` enseña el SQL. Míralo a menudo.

## El problema N+1

```text
foreach (var autor in autores)          1 consulta
    … autor.Libros …                    y otra por cada autor
```

Con 100 autores son 101 consultas. Se evita con `Include` o, mejor, con un `Select` que pida solo lo
que vas a mostrar.

## Cambiar las tablas: migraciones

`EnsureCreated` sirve para pruebas. En un proyecto real:

```text
dotnet tool install --global dotnet-ef
dotnet ef migrations add CrearLibros
dotnet ef database update
dotnet ef migrations script --idempotent      SQL para revisar y aplicar en producción
```

Lee cada migración antes de aplicarla: renombrar una propiedad puede salir como borrar una columna y
crear otra, con pérdida de datos.

## Muchos registros

```text
await bd.Libros.Where(l => l.Paginas == 0).ExecuteDeleteAsync();
```

Un solo `DELETE`, sin traer nada. `ExecuteUpdateAsync` hace lo mismo con los cambios. Se aplican al
momento, sin `SaveChanges`.

## Error común

Devolver las entidades directamente desde una API. Se escapan campos internos, y un autor con libros
que tienen autor produce un ciclo. Devuelve un `record` con lo justo.

Sigue con el proyecto de [gastos](proyecto_gastos.md) o con una [API](api_aspnet.md).
