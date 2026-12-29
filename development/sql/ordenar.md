# Ordenar y limitar

Sin `ORDER BY`, el orden de las filas no está garantizado, aunque hoy parezca siempre el
mismo.

```sql
SELECT nombre, precio FROM productos ORDER BY precio DESC LIMIT 3;
```

| nombre | precio |
|---|---|
| Portátil | 900 |
| Monitor | 180 |
| Silla | 120 |

`ASC` (de menor a mayor) es el valor por defecto y `DESC` lo invierte.

## Varios criterios

El segundo decide los empates del primero, y cada uno tiene su dirección:

```sql
SELECT nombre, puesto, sueldo
FROM empleados
WHERE puesto <> 'sistemas'
ORDER BY puesto, sueldo DESC, nombre;
```

| nombre | puesto | sueldo |
|---|---|---|
| Rosa | dirección | 5000 |
| Tomás | ventas | 3200 |
| Iván | ventas | 2100 |
| Nora | ventas | 2100 |

Se puede ordenar por una expresión o por un alias: `ORDER BY precio * stock` o
`ORDER BY valor`.

## Dónde van los nulos

```sql
SELECT nombre, correo FROM clientes WHERE id <= 4 ORDER BY correo NULLS LAST;
```

| nombre | correo |
|---|---|
| Ana | ana@ejemplo.com |
| Bruno | bruno@ejemplo.com |
| Diego | diego@ejemplo.com |
| Carla | `NULL` |

SQLite y MySQL ponen los nulos primero; PostgreSQL y Oracle, al final. `NULLS FIRST` y
`NULLS LAST` lo dejan claro, salvo en MySQL, que no los admite.

## Paginar

`OFFSET` salta filas. La segunda página de tres:

```sql
SELECT id, nombre FROM productos ORDER BY id LIMIT 3 OFFSET 3;
```

| id | nombre |
|---|---|
| 4 | Monitor |
| 5 | Cuaderno |
| 6 | Bolígrafo |

Dos precauciones:

- El orden debe ser **único**. Si se ordena solo por precio y hay empates, una fila puede
  salir en dos páginas y otra en ninguna. Se añade el `id` al final.
- `OFFSET 100000` lee y descarta cien mil filas. En tablas grandes se continúa desde la
  última vista:

```sql
SELECT id, nombre FROM productos WHERE id > 6 ORDER BY id LIMIT 3;
```

| id | nombre |
|---|---|
| 7 | Silla |
| 8 | Lámpara |
| 9 | Cafetera |

SQL Server y Oracle escriben el límite de otra forma: `FETCH FIRST 3 ROWS ONLY`, que es la
estándar y también entiende PostgreSQL.

Sigue con [funciones de texto y números](funciones.md).
