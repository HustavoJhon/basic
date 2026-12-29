# JSON en SQL

Un documento JSON cabe en una columna. Es útil para datos que varían de una fila a otra, como las
características de cada producto.

```sql
CREATE TABLE fichas (
    producto_id INTEGER PRIMARY KEY REFERENCES productos (id),
    datos       TEXT NOT NULL CHECK (json_valid(datos))
);

INSERT INTO fichas VALUES
    (1, '{"marca": "Nova", "ram": 16, "puertos": ["usb", "hdmi"]}'),
    (4, '{"marca": "Vista", "pulgadas": 27, "puertos": ["hdmi"]}');

SELECT producto_id, datos ->> 'marca' AS marca, datos ->> 'ram' AS ram FROM fichas;
```

| producto_id | marca | ram |
|---|---|---|
| 1 | Nova | 16 |
| 4 | Vista | `NULL` |

`->>` devuelve el valor y `->`, un fragmento de JSON. Lo que no existe da `NULL`.

```sql
SELECT datos -> 'marca' AS json, datos ->> 'marca' AS texto, datos ->> '$.puertos[0]' AS puerto
FROM fichas
WHERE producto_id = 1;
```

| json | texto | puerto |
|---|---|---|
| "Nova" | Nova | usb |

Los textos en formato JSON conservan sus comillas. Para comparar, usa `->>`.

## Una lista como filas

`json_each` convierte cada elemento en una fila, y a partir de ahí es SQL normal:

```sql
SELECT p.nombre, puerto.value AS puerto
FROM fichas AS f
JOIN productos AS p ON p.id = f.producto_id
JOIN json_each(f.datos, '$.puertos') AS puerto
ORDER BY p.nombre, puerto;
```

| nombre | puerto |
|---|---|
| Monitor | hdmi |
| Portátil | hdmi |
| Portátil | usb |

## Cambiar una parte

```sql
UPDATE fichas SET datos = json_set(datos, '$.ram', 32) WHERE producto_id = 1;
SELECT datos ->> 'ram' AS ram FROM fichas WHERE producto_id = 1;
```

| ram |
|---|
| 32 |

## Crear JSON

Devuelve un pedido con sus líneas en una sola fila, listo para una API:

```sql
SELECT json_object(
    'pedido', p.id,
    'lineas', json_group_array(json_object('producto', l.producto_id, 'cantidad', l.cantidad))
) AS respuesta
FROM pedidos AS p
JOIN lineas AS l ON l.pedido_id = p.id
WHERE p.id = 1
GROUP BY p.id;
```

| respuesta |
|---|
| {"pedido":1,"lineas":[{"producto":1,"cantidad":1},{"producto":2,"cantidad":1}]} |

## En PostgreSQL

El tipo `jsonb` valida el documento, lo guarda en binario y admite un índice para buscar dentro:

```postgresql
CREATE TABLE fichas (producto_id integer PRIMARY KEY, datos jsonb NOT NULL);
CREATE INDEX fichas_datos ON fichas USING gin (datos);

SELECT producto_id FROM fichas WHERE datos @> '{"marca": "Nova"}';
```

## ¿Columna o JSON?

Si un dato lo tienen todas las filas, se filtra a menudo o relaciona tablas, merece una
**columna**: tiene tipo, restricciones y clave foránea, y JSON no. Guardar una lista de `id` en un
JSON es volver a los problemas de una tabla sin [normalizar](normalizacion.md).

Sigue con [seguridad en SQL](seguridad.md).
