# F30 — SQL: ruta completa, conceptos y práctica

SQL pasa de 9 lecciones sin contenido a 38, en ocho módulos. Cada una tiene su documento,
una ficha de conceptos con tres preguntas y entre dos y cuatro ejercicios.

| | Cantidad |
|---|---|
| Documentos en `development/sql/` | 38 |
| Fichas de conceptos | 38, con 114 preguntas |
| Ejercicios | 95: 45 fáciles, 39 medios y 11 difíciles |

Es la primera ruta, después de C#, con cuestionarios: una lección se completa al entender
el documento, aprobar el cuestionario y resolver los ejercicios fáciles.

## Una sola base de datos

Documentos y ejercicios usan la misma tienda, para no aprender un esquema nuevo cada vez.
Está en `development/sql/tienda.sql` y, copiada, en `src/code_lab/runners/sql/`; una
prueba comprueba que las dos son iguales. Tiene a propósito clientes sin pedidos, un
producto sin categoría y correos que faltan, que es donde suelen fallar las consultas.

## Runner

`runners/sql.rs` ejecuta el código dentro de BASIC, con el SQLite que ya usa la
aplicación: no hay que instalar nada. Cada caso crea una base nueva en memoria.

La entrada de un caso es SQL. Lo que va antes de `-- después` prepara los datos y lo que
va detrás comprueba el resultado cuando el código ya ha terminado:

```sql
CREATE TABLE autores (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);
-- después
INSERT INTO libros VALUES (2, 'Anónimo', 9);
SELECT * FROM libros;
```

- Cada fila es una línea, con las columnas separadas por ` | ` y los nulos como `NULL`.
- Si una comprobación viola una restricción, se escribe `rechazado: FOREIGN KEY`. Así se
  practica el diseño: importa qué acepta la tabla, no cómo está escrita.
- De `EXPLAIN QUERY PLAN` solo se guarda la descripción, para los ejercicios de índices.
- Una transacción que queda abierta se deshace, como al cerrar la conexión.
- Los casos ocultos cambian los datos, para que no baste con escribir el resultado.

Las claves foráneas están activas y las comillas dobles no valen para textos, como en
PostgreSQL. No se puede usar `ATTACH`, hay un máximo de 500 filas y una consulta sin fin
se interrumpe al cumplirse el tiempo.

## Pantalla del ejercicio

- El ejemplo separa lo que hay antes, lo que se comprueba después y lo que se muestra.
- Un caso fallido de varias líneas se compara en dos columnas, línea a línea.

## Comprobaciones

Una prueba ejecuta todas las soluciones y todos los códigos de partida: las primeras deben
superar sus casos y los segundos, no. Al no depender de ninguna herramienta, se ejecuta
siempre. Los ejemplos de los documentos se han ejecutado en SQLite, y los de PostgreSQL,
en PostgreSQL. Los de MySQL no se han probado.
