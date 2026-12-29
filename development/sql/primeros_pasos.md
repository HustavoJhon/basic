# Primeros pasos con SQL

Todos los apuntes usan la misma tienda de ejemplo. Conviene tenerla abierta y probar cada
consulta mientras se lee.

## Motores

El **motor** es el programa que guarda los datos y entiende SQL. Todos comparten lo básico y
difieren en los detalles.

| Motor | Úsalo para |
|---|---|
| SQLite | aprender, móviles, programas de escritorio: es un solo archivo, sin servidor |
| PostgreSQL | casi cualquier aplicación nueva con servidor |
| MySQL y MariaDB | muchas webs y alojamientos |
| SQL Server y Oracle | empresas que ya los usan |

Estos apuntes usan **SQLite**, y avisan cuando otro motor es distinto.

## Crear la tienda

```bash
cd development/sql
sqlite3 tienda.db < tienda.sql
sqlite3 -box -cmd "PRAGMA foreign_keys = ON;" tienda.db
```

Ese `PRAGMA` activa la comprobación de las claves foráneas, que `sqlite3` trae apagada.

Dentro de `sqlite3`, las órdenes que empiezan por punto son del programa, no de SQL:

| Orden | Qué hace |
|---|---|
| `.tables` | lista las tablas |
| `.schema pedidos` | muestra cómo se creó una tabla |
| `.mode box` | dibuja los resultados en una tabla |
| `.read archivo.sql` | ejecuta un archivo |
| `.quit` | sale |

Si estropeas los datos, borra `tienda.db` y vuelve a crearla.

## Las tablas

| Tabla | Columnas |
|---|---|
| `clientes` | `id`, `nombre`, `ciudad`, `correo`, `alta` |
| `categorias` | `id`, `nombre` |
| `productos` | `id`, `nombre`, `categoria_id`, `precio`, `stock` |
| `pedidos` | `id`, `cliente_id`, `fecha`, `estado` |
| `lineas` | `pedido_id`, `producto_id`, `cantidad`, `precio` |
| `empleados` | `id`, `nombre`, `puesto`, `sueldo`, `jefe_id` |

`lineas` dice qué productos lleva cada pedido. Guarda su propio `precio` porque el del
producto puede cambiar después. Los importes son euros enteros.

## La primera consulta

```sql
SELECT nombre, precio
FROM productos
WHERE precio > 100;
```

| nombre | precio |
|---|---|
| Portátil | 900 |
| Monitor | 180 |
| Silla | 120 |

Se lee casi como una frase: elige el nombre y el precio, de los productos, donde el precio
pase de 100.

## Cómo se escribe

- Cada sentencia termina en `;`.
- Las palabras clave no distinguen mayúsculas. Escribirlas en mayúsculas es una costumbre
  que ayuda a leer.
- Los **textos** van entre comillas simples: `'Lima'`. Las dobles son para nombres de
  tablas o columnas con caracteres raros: `"fecha de alta"`.
- Una comilla dentro de un texto se escribe dos veces: `'D''Angelo'`.
- `--` empieza un comentario hasta el final de la línea y `/* */` encierra uno largo.

```sql
-- El texto sí distingue mayúsculas
SELECT count(*) AS con_mayuscula FROM clientes WHERE ciudad = 'Lima';
```

| con_mayuscula |
|---|
| 3 |

```sql
SELECT count(*) AS con_minuscula FROM clientes WHERE ciudad = 'lima';
```

| con_minuscula |
|---|
| 0 |

Sigue con [tipos de datos en SQL](tipos.md).
