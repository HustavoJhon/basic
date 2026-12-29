# Condiciones con CASE

`CASE` elige un valor según una condición. Es el `if` de SQL, pero devuelve un valor, así que
cabe en cualquier sitio donde quepa una columna.

```sql
SELECT nombre, stock,
    CASE
        WHEN stock = 0  THEN 'agotado'
        WHEN stock < 10 THEN 'quedan pocos'
        ELSE 'disponible'
    END AS situacion
FROM productos
WHERE categoria_id <> 2;
```

| nombre | stock | situacion |
|---|---|---|
| Portátil | 5 | quedan pocos |
| Ratón | 40 | disponible |
| Teclado | 25 | disponible |
| Monitor | 0 | agotado |
| Lámpara | 15 | disponible |
| Cafetera | 0 | agotado |

Se queda con la **primera** condición verdadera, por eso van de la más concreta a la más
general. Sin `ELSE`, lo que no encaja es `NULL`.

## Forma corta

Para comparar siempre lo mismo con valores fijos:

```sql
SELECT id,
    CASE estado
        WHEN 'pendiente' THEN 1
        WHEN 'enviado'   THEN 2
        ELSE 3
    END AS prioridad
FROM pedidos
WHERE id >= 8;
```

| id | prioridad |
|---|---|
| 8 | 3 |
| 9 | 2 |
| 10 | 1 |
| 11 | 1 |
| 12 | 1 |

## Ordenar a medida

```sql
SELECT id, estado
FROM pedidos
WHERE id >= 8
ORDER BY CASE estado WHEN 'pendiente' THEN 1 WHEN 'enviado' THEN 2 ELSE 3 END, id;
```

| id | estado |
|---|---|
| 10 | pendiente |
| 11 | pendiente |
| 12 | pendiente |
| 9 | enviado |
| 8 | entregado |

## Contar por condición

Dentro de una suma convierte filas en columnas. Es la forma habitual de hacer una tabla
dinámica:

```sql
SELECT
    sum(CASE WHEN estado = 'entregado' THEN 1 ELSE 0 END) AS entregados,
    sum(CASE WHEN estado = 'cancelado' THEN 1 ELSE 0 END) AS cancelados,
    count(*) AS todos
FROM pedidos;
```

| entregados | cancelados | todos |
|---|---|---|
| 6 | 1 | 12 |

SQLite y PostgreSQL tienen una forma más breve: `count(*) FILTER (WHERE estado = 'entregado')`.

## Errores frecuentes

- Olvidar `END`.
- Devolver tipos distintos en cada rama, como un número y un texto. PostgreSQL lo rechaza.
- Usar `CASE` en un `WHERE` cuando basta con `AND` y `OR`.

Sigue con [resumir con funciones de agregación](agregacion.md).
