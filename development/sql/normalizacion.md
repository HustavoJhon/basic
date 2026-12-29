# Normalización

Normalizar es repartir los datos para que **cada hecho esté en un solo sitio**. Así no puede
haber dos versiones que se contradigan.

## El problema

| pedido | cliente | telefono | productos | ciudad | pais |
|---|---|---|---|---|---|
| 1 | Ana | 555-1 | Ratón, Teclado | Lima | Perú |
| 2 | Ana | 555-9 | Silla | Lima | Perú |

- **Actualización**: el teléfono de Ana está dos veces y ya no coincide.
- **Inserción**: no se puede guardar un cliente que aún no ha comprado.
- **Borrado**: al borrar el pedido 2 se pierde que existe la silla.

## Primera forma normal: un valor por celda

«Ratón, Teclado» es una lista. No se puede contar, ni relacionar con el precio, ni buscar sin
errores. Cada producto pasa a ser una fila de otra tabla.

## Segunda: depender de toda la clave

Afecta a las tablas con clave de varias columnas. En `lineas (pedido_id, producto_id)`, el
nombre del producto depende solo de `producto_id`: su sitio es `productos`.

## Tercera: depender solo de la clave

Ningún dato debe depender de otro que no sea la clave. El país depende de la ciudad, no del
pedido: va en una tabla `ciudades`.

Se resume en una frase: cada columna describe **la clave, toda la clave y nada más que la
clave**.

## El resultado

```sql
SELECT c.nombre AS cliente, pr.nombre AS producto, l.cantidad, l.precio
FROM pedidos AS p
JOIN clientes  AS c  ON c.id = p.cliente_id
JOIN lineas    AS l  ON l.pedido_id = p.id
JOIN productos AS pr ON pr.id = l.producto_id
WHERE p.id = 1
ORDER BY pr.id;
```

| cliente | producto | cantidad | precio |
|---|---|---|---|
| Ana | Portátil | 1 | 850 |
| Ana | Ratón | 1 | 20 |

Los datos están repartidos, y un `JOIN` los reúne cuando hacen falta.

## No todo lo repetido es redundante

`lineas.precio` y `productos.precio` parecen lo mismo, pero son hechos distintos: lo que costó
aquel día y lo que cuesta hoy.

```sql
SELECT p.nombre, l.precio AS pagado, p.precio AS actual
FROM lineas AS l
JOIN productos AS p ON p.id = l.producto_id
WHERE l.precio <> p.precio;
```

| nombre | pagado | actual |
|---|---|---|
| Portátil | 850 | 900 |
| Silla | 110 | 120 |

Sin esa columna, subir un precio cambiaría las facturas antiguas.

## Desnormalizar

A veces se duplica un dato a propósito para leer más rápido, como el total de un pedido. Es
razonable si hay un problema de rendimiento **medido** y algo mantiene la copia al día: un
disparador, una vista materializada o un proceso. Empieza siempre por el diseño normalizado.

Sigue con [cambiar la estructura: ALTER TABLE y migraciones](cambiar_esquema.md).
