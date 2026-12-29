# NULL: el valor que falta

`NULL` significa que un dato no se conoce o no existe. No es cero, ni un texto vacío, ni
falso.

## No se compara con =

Comparar algo con un valor desconocido da un resultado desconocido, ni verdadero ni falso:

```sql
SELECT NULL = NULL AS igual, NULL <> 1 AS distinto, NULL IS NULL AS es_nulo;
```

| igual | distinto | es_nulo |
|---|---|---|
| `NULL` | `NULL` | 1 |

`WHERE` solo deja pasar lo verdadero, así que `correo = NULL` nunca encuentra nada. Se usa
`IS NULL` o `IS NOT NULL`:

```sql
SELECT nombre FROM clientes WHERE correo IS NULL;
```

| nombre |
|---|
| Carla |
| Fabio |

## Filas que desaparecen

La tarjeta regalo no tiene categoría. Al pedir los productos que **no** son de la 1, tampoco
aparece:

```sql
SELECT nombre FROM productos WHERE categoria_id <> 1;
```

| nombre |
|---|
| Cuaderno |
| Bolígrafo |
| Silla |
| Lámpara |
| Cafetera |

Hay que incluirla de forma expresa:

```sql
SELECT nombre FROM productos WHERE categoria_id <> 1 OR categoria_id IS NULL;
```

| nombre |
|---|
| Cuaderno |
| Bolígrafo |
| Silla |
| Lámpara |
| Cafetera |
| Tarjeta regalo |

`IS DISTINCT FROM` compara tratando `NULL` como un valor más. Aquí equivale a la anterior:
`WHERE categoria_id IS DISTINCT FROM 1`.

## Lógica de tres valores

| Expresión | Resultado | Motivo |
|---|---|---|
| `NULL AND 0` | falso | con un falso basta |
| `NULL AND 1` | desconocido | depende del que falta |
| `NULL OR 1` | verdadero | con un verdadero basta |
| `NOT NULL` | desconocido | lo contrario de no saber es no saber |

## Contagia las operaciones

```sql
SELECT 5 + NULL AS suma, 'hola ' || NULL AS texto;
```

| suma | texto |
|---|---|
| `NULL` | `NULL` |

`COALESCE` devuelve el primer valor que no es nulo:

```sql
SELECT nombre, coalesce(correo, 'sin correo') AS contacto FROM clientes WHERE id <= 3;
```

| nombre | contacto |
|---|---|
| Ana | ana@ejemplo.com |
| Bruno | bruno@ejemplo.com |
| Carla | sin correo |

`NULLIF(a, b)` hace lo contrario: da `NULL` si los dos son iguales. Sirve para no dividir entre
cero: `total / NULLIF(cantidad, 0)`.

## La trampa de NOT IN

Si la lista contiene un `NULL`, `NOT IN` no devuelve **ninguna** fila, porque no se puede
asegurar que el valor sea distinto del desconocido:

```sql
SELECT count(*) AS encontrados
FROM categorias
WHERE id NOT IN (SELECT categoria_id FROM productos);
```

| encontrados |
|---|
| 0 |

Jardín no tiene productos y aun así no aparece. La solución es `NOT EXISTS`, que se ve en
[EXISTS](exists.md), o quitar los nulos de la lista.

Sigue con [ordenar y limitar](ordenar.md).
