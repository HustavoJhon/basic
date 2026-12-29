# De SQLite a PostgreSQL y MySQL

El SQL de estos apuntes sirve en casi todos los motores. Estas son las diferencias que más se
notan al cambiar.

## Lo que cambia

| | SQLite | PostgreSQL | MySQL |
|---|---|---|---|
| Instalación | un archivo | servidor | servidor |
| Tipos | flexibles, salvo `STRICT` | estrictos | estrictos |
| Clave automática | `INTEGER PRIMARY KEY` | `GENERATED … AS IDENTITY` | `AUTO_INCREMENT` |
| Booleano | 0 y 1 | `boolean` | 0 y 1 |
| Unir textos | `\|\|` | `\|\|` | `concat()` |
| Mayúsculas en `LIKE` | no distingue | distingue; `ILIKE` no | no suele distinguir |
| Nombres con espacios | `"nombre"` | `"nombre"` | `` `nombre` `` |
| Upsert | `ON CONFLICT` | `ON CONFLICT` | `ON DUPLICATE KEY` |
| `RETURNING` | sí | sí | no |
| `FULL JOIN` | sí | sí | no |
| Escrituras a la vez | una | muchas | muchas |

## PostgreSQL con Docker

```bash
docker run --name tienda -e POSTGRES_PASSWORD=aprender -p 5432:5432 -d postgres
psql -h localhost -U postgres
```

| `psql` | `sqlite3` | Qué hace |
|---|---|---|
| `\dt` | `.tables` | lista las tablas |
| `\d pedidos` | `.schema pedidos` | describe una tabla |
| `\i archivo.sql` | `.read archivo.sql` | ejecuta un archivo |
| `\x` | `.mode line` | una columna por línea |
| `\q` | `.quit` | sale |

`tienda.sql` funciona también en PostgreSQL, sin cambios.

## Lo que se gana

Tipos propios, como listas y rangos:

```postgresql
SELECT array_agg(nombre ORDER BY nombre) AS nombres FROM clientes WHERE ciudad = 'Quito';
```

Una fila por grupo con `DISTINCT ON`:

```postgresql
SELECT DISTINCT ON (cliente_id) cliente_id, id, fecha
FROM pedidos
ORDER BY cliente_id, fecha DESC, id DESC;
```

Y una subconsulta por fila que puede devolver varias, con `LATERAL`:

```postgresql
SELECT c.nombre, ultimos.fecha
FROM clientes AS c
CROSS JOIN LATERAL (
    SELECT fecha FROM pedidos WHERE cliente_id = c.id ORDER BY fecha DESC LIMIT 2
) AS ultimos;
```

## Errores que SQLite no avisa

Al pasar a PostgreSQL suelen aparecer:

- columnas en el `SELECT` que no están en el `GROUP BY`;
- alias del `SELECT` usados en el `WHERE`;
- textos guardados en columnas numéricas;
- comparar tipos distintos sin convertir: `WHERE codigo = 5` si `codigo` es texto.

## ¿Cuál elegir?

SQLite si los datos los usa un solo programa en un solo equipo: escritorio, móvil, pruebas o una web
pequeña. Si hay varios servidores o muchas escrituras a la vez, PostgreSQL es una buena opción por
defecto.

Sigue con [un informe de ventas paso a paso](informe.md).
