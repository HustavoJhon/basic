# Relaciones y claves foráneas

## Uno a muchos

La clave foránea va en el lado «muchos». Un autor tiene muchos libros, así que cada libro
guarda su autor:

```sql
CREATE TABLE autores (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL
);

CREATE TABLE libros (
    id       INTEGER PRIMARY KEY,
    titulo   TEXT NOT NULL,
    autor_id INTEGER NOT NULL REFERENCES autores (id)
);

INSERT INTO autores VALUES (1, 'Borges');
INSERT INTO libros VALUES (1, 'Ficciones', 1);
INSERT INTO libros VALUES (2, 'Anónimo', 7);
```

```text
Error: FOREIGN KEY constraint failed
```

Si `autor_id` admitiera `NULL`, la relación sería opcional.

## Muchos a muchos

Un libro puede tener varias etiquetas, y una etiqueta, varios libros. Hace falta una tabla
intermedia con las dos claves:

```sql
CREATE TABLE etiquetas (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL UNIQUE);

CREATE TABLE libro_etiqueta (
    libro_id    INTEGER NOT NULL REFERENCES libros (id) ON DELETE CASCADE,
    etiqueta_id INTEGER NOT NULL REFERENCES etiquetas (id),
    PRIMARY KEY (libro_id, etiqueta_id)
);

INSERT INTO etiquetas VALUES (1, 'cuento'), (2, 'clásico');
INSERT INTO libro_etiqueta VALUES (1, 1), (1, 2);

SELECT l.titulo, e.nombre AS etiqueta
FROM libros AS l
JOIN libro_etiqueta AS le ON le.libro_id = l.id
JOIN etiquetas AS e ON e.id = le.etiqueta_id
ORDER BY e.nombre;
```

| titulo | etiqueta |
|---|---|
| Ficciones | clásico |
| Ficciones | cuento |

La clave primaria doble impide poner dos veces la misma etiqueta. Si la relación tiene datos
propios, como la cantidad de un pedido, van en esa tabla.

## Uno a uno

Es una clave foránea que además es única. Se usa para separar datos opcionales o delicados:
`usuario_id INTEGER PRIMARY KEY REFERENCES usuarios (id)`.

## Qué pasa al borrar

| Opción | Al borrar el padre |
|---|---|
| `RESTRICT` o nada | se rechaza si tiene hijos |
| `CASCADE` | se borran también los hijos |
| `SET NULL` | los hijos se quedan sin padre |

```sql
DELETE FROM libros WHERE id = 1;
SELECT count(*) AS etiquetas_del_libro FROM libro_etiqueta;
```

| etiquetas_del_libro |
|---|
| 0 |

`CASCADE` es adecuado cuando el hijo no tiene sentido solo: las líneas de un pedido. Para un
cliente con pedidos es peligroso, porque borraría el historial de ventas.

## Dos avisos

- `sqlite3` no comprueba las claves foráneas si no se activan en cada conexión con
  `PRAGMA foreign_keys = ON;`.
- PostgreSQL y SQLite no crean un índice para la clave foránea. Casi siempre conviene añadirlo:
  se usa en cada `JOIN` y al borrar el padre.

Sigue con [normalización](normalizacion.md).
