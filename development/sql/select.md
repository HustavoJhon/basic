# Consultar con SELECT

`SELECT` elige las columnas y `FROM`, la tabla. El resultado siempre es otra tabla.

```sql
SELECT nombre, precio, stock FROM productos WHERE categoria_id = 1;
```

| nombre | precio | stock |
|---|---|---|
| Portátil | 900 | 5 |
| Ratón | 20 | 40 |
| Teclado | 45 | 25 |
| Monitor | 180 | 0 |

`SELECT *` trae todas las columnas. Es cómodo para explorar, pero en un programa se escriben
las que hacen falta: se transfieren menos datos y nada se rompe si la tabla cambia.

## Calcular columnas

Una columna puede ser una expresión. `AS` le da nombre.

```sql
SELECT nombre, precio * stock AS valor_almacen
FROM productos
WHERE categoria_id = 1;
```

| nombre | valor_almacen |
|---|---|
| Portátil | 4500 |
| Ratón | 800 |
| Teclado | 1125 |
| Monitor | 0 |

El alias no cambia la tabla, solo el resultado. Si lleva espacios o tildes conflictivas, va
entre comillas dobles: `AS "valor total"`.

## Unir textos

```sql
SELECT nombre || ' (' || ciudad || ')' AS cliente FROM clientes WHERE id <= 2;
```

| cliente |
|---|
| Ana (Lima) |
| Bruno (Quito) |

`||` es el operador estándar. MySQL usa la función `concat`.

## Quitar repetidos

```sql
SELECT DISTINCT ciudad FROM clientes ORDER BY ciudad;
```

| ciudad |
|---|
| Bogotá |
| Cusco |
| Lima |
| Quito |

`DISTINCT` se aplica a la fila entera, no a una columna: `SELECT DISTINCT ciudad, nombre`
devuelve las ocho filas, porque ninguna pareja se repite.

## En qué orden se ejecuta

Una consulta no se ejecuta en el orden en que se escribe:

1. `FROM` y `JOIN`: de dónde salen las filas
2. `WHERE`: qué filas se quedan
3. `GROUP BY`: cómo se agrupan
4. `HAVING`: qué grupos se quedan
5. `SELECT`: qué columnas se calculan
6. `DISTINCT`: sin repetidos
7. `ORDER BY`: en qué orden
8. `LIMIT`: cuántas

Esto explica muchos errores. Por ejemplo, el alias del `SELECT` todavía no existe en el
`WHERE`, aunque SQLite lo permita; en PostgreSQL esta consulta falla:

```postgresql
SELECT nombre, precio * stock AS valor FROM productos WHERE valor > 1000;
```

Hay que repetir la expresión: `WHERE precio * stock > 1000`.

Sigue con [filtrar filas con WHERE](filtrar.md).
