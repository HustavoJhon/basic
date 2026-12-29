# SQL

El lenguaje para consultar y modificar bases de datos relacionales. Sirve casi igual en
SQLite, PostgreSQL y MySQL, y se usa desde cualquier lenguaje de programación.

Todas las lecciones usan la misma tienda de ejemplo, [`tienda.sql`](tienda.sql): clientes,
productos, categorías, pedidos y empleados. Los ejercicios de Code Lab, también.

## Orden de lectura

### Fundamentos

1. [El modelo relacional](modelo_relacional.md): tablas, filas, claves y relaciones.
2. [Primeros pasos](primeros_pasos.md): motores, la tienda y cómo se escribe SQL.
3. [Tipos de datos](tipos.md): números, texto, fechas, dinero y conversiones.

### Consultar una tabla

4. [SELECT](select.md): elegir y calcular columnas.
5. [Filtrar](filtrar.md): `WHERE`, `IN`, `BETWEEN` y `LIKE`.
6. [NULL](nulos.md): el valor que falta y sus trampas.
7. [Ordenar y limitar](ordenar.md): `ORDER BY`, `LIMIT` y paginación.
8. [Texto y números](funciones.md): funciones que transforman cada valor.
9. [Fechas](fechas.md): rangos, partes y diferencias.
10. [Condiciones](condicionales.md): `CASE` y tablas dinámicas.

### Resumir y combinar

11. [Agregación](agregacion.md): `count`, `sum`, `avg`, `min` y `max`.
12. [Agrupar](agrupar.md): `GROUP BY` y `HAVING`.
13. [JOIN](joins.md): combinar tablas relacionadas.
14. [JOIN externos](joins_externos.md): conservar y encontrar lo que no tiene pareja.
15. [Varios JOIN](joins_multiples.md): muchas tablas sin multiplicar filas.
16. [Conjuntos](conjuntos.md): `UNION`, `INTERSECT` y `EXCEPT`.

### Modificar datos

17. [Insertar, actualizar y borrar](modificar.md): cambiar datos con seguridad.
18. [Upsert y RETURNING](upsert.md): insertar o actualizar en un paso.

### Consultas avanzadas

19. [Subconsultas](subconsultas.md): una consulta dentro de otra.
20. [EXISTS](exists.md): preguntar si hay alguna fila, o ninguna.
21. [WITH](cte.md): dividir una consulta en pasos con nombre.
22. [Recursivas](recursivas.md): jerarquías, series y calendarios.
23. [Funciones de ventana](ventanas.md): clasificar sin perder filas.
24. [Acumulados](acumulados.md): totales que avanzan y comparación con la fila anterior.

### Diseño

25. [Crear tablas](crear_tablas.md): columnas y restricciones.
26. [Relaciones](relaciones.md): claves foráneas y tablas intermedias.
27. [Normalización](normalizacion.md): cada dato en un solo sitio.
28. [Cambiar la estructura](cambiar_esquema.md): `ALTER TABLE` y migraciones.
29. [Vistas y disparadores](vistas.md): consultas con nombre y reacciones automáticas.

### Fiabilidad y rendimiento

30. [Transacciones](transacciones.md): todo o nada.
31. [Concurrencia](concurrencia.md): cambios a la vez sin pisarse.
32. [Índices](indices.md): encontrar filas sin recorrer la tabla.
33. [Planes de ejecución](planes.md): averiguar por qué una consulta es lenta.
34. [JSON](json.md): leer y crear documentos.
35. [Seguridad](seguridad.md): inyección, permisos y copias.
36. [De un motor a otro](motores.md): diferencias entre SQLite, PostgreSQL y MySQL.

### Proyectos

37. [Informe de ventas](informe.md): de la pregunta a unas cifras que cuadran.
38. [Diseñar una biblioteca](proyecto.md): de los requisitos al esquema.

Las 18 primeras cubren el uso diario. Los `JOIN` (13 a 15) y los nulos (6) son lo que más
errores provoca: merece la pena repetirlos.

## Cómo probar los ejemplos

Con [`sqlite3`](https://sqlite.org/download.html), desde esta carpeta:

```bash
sqlite3 tienda.db < tienda.sql
sqlite3 -box -cmd "PRAGMA foreign_keys = ON;" tienda.db
```

Los ejemplos están probados en SQLite; los que son de PostgreSQL o MySQL lo indican. En
Code Lab no hace falta instalar nada: BASIC ya incluye SQLite.

## Para ampliar

- [Documentación de PostgreSQL](https://www.postgresql.org/docs/current/), la más completa.
- [SQL de SQLite](https://sqlite.org/lang.html), la referencia del motor de los ejemplos.
- [Use The Index, Luke](https://use-the-index-luke.com/es), índices y rendimiento.
