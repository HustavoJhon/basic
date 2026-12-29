# Proyecto: diseñar una biblioteca

Diseña desde cero la base de datos de una biblioteca. Intenta cada paso antes de mirar la solución.

## 1. Los requisitos

- Hay libros y, de cada uno, varios **ejemplares** físicos.
- Un libro puede tener varios autores.
- Los socios se llevan ejemplares prestados durante 15 días.
- Un ejemplar no puede estar prestado dos veces a la vez.
- Hay que saber quién tiene qué, y qué está fuera de plazo.

## 2. Tablas y relaciones

Los nombres suelen ser tablas y los verbos, relaciones:

| Relación | Tipo | Solución |
|---|---|---|
| libro – autor | muchos a muchos | tabla `libro_autor` |
| libro – ejemplar | uno a muchos | `ejemplares.libro_id` |
| socio – ejemplar | muchos a muchos, con fechas | tabla `prestamos` |

## 3. El esquema

```sql
CREATE TABLE libros (
    id     INTEGER PRIMARY KEY,
    titulo TEXT NOT NULL
);

CREATE TABLE autores (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL UNIQUE
);

CREATE TABLE libro_autor (
    libro_id INTEGER NOT NULL REFERENCES libros (id) ON DELETE CASCADE,
    autor_id INTEGER NOT NULL REFERENCES autores (id),
    PRIMARY KEY (libro_id, autor_id)
);

CREATE TABLE ejemplares (
    id       INTEGER PRIMARY KEY,
    libro_id INTEGER NOT NULL REFERENCES libros (id)
);

CREATE TABLE socios (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL,
    correo TEXT NOT NULL UNIQUE
);

CREATE TABLE prestamos (
    id          INTEGER PRIMARY KEY,
    ejemplar_id INTEGER NOT NULL REFERENCES ejemplares (id),
    socio_id    INTEGER NOT NULL REFERENCES socios (id),
    desde       TEXT NOT NULL,
    hasta       TEXT NOT NULL,
    devuelto    TEXT,
    CHECK (desde < hasta)
);
```

`devuelto` es `NULL` mientras el libro está fuera: aquí la falta de valor tiene un significado
claro.

## 4. La regla difícil

Un ejemplar puede tener muchos préstamos, pero solo **uno sin devolver**. Lo garantiza un índice
único parcial:

```sql
CREATE UNIQUE INDEX prestamo_activo ON prestamos (ejemplar_id) WHERE devuelto IS NULL;
CREATE INDEX prestamos_socio ON prestamos (socio_id);

INSERT INTO libros VALUES (1, 'Buenos presagios'), (2, 'Rayuela');
INSERT INTO autores VALUES (1, 'Pratchett'), (2, 'Gaiman'), (3, 'Cortázar');
INSERT INTO libro_autor VALUES (1, 1), (1, 2), (2, 3);
INSERT INTO ejemplares VALUES (1, 1), (2, 1), (3, 2);
INSERT INTO socios VALUES (1, 'Ana', 'ana@ejemplo.com'), (2, 'Leo', 'leo@ejemplo.com');
INSERT INTO prestamos (ejemplar_id, socio_id, desde, hasta, devuelto) VALUES
    (1, 1, '2026-03-01', '2026-03-16', '2026-03-10'),
    (1, 2, '2026-03-12', '2026-03-27', NULL),
    (3, 1, '2026-04-02', '2026-04-17', NULL);

INSERT INTO prestamos (ejemplar_id, socio_id, desde, hasta)
VALUES (1, 1, '2026-03-20', '2026-04-04');
```

```text
Error: UNIQUE constraint failed: prestamos.ejemplar_id
```

## 5. Las consultas

Préstamos fuera de plazo el 5 de abril:

```sql
SELECT s.nombre, l.titulo, julianday('2026-04-05') - julianday(p.hasta) AS dias_de_retraso
FROM prestamos AS p
JOIN socios     AS s ON s.id = p.socio_id
JOIN ejemplares AS e ON e.id = p.ejemplar_id
JOIN libros     AS l ON l.id = e.libro_id
WHERE p.devuelto IS NULL AND p.hasta < '2026-04-05';
```

| nombre | titulo | dias_de_retraso |
|---|---|---|
| Leo | Buenos presagios | 9.0 |

Cuántos ejemplares quedan de cada libro, y sus autores:

```sql
SELECT l.titulo,
    (SELECT group_concat(a.nombre, ', ' ORDER BY a.nombre)
     FROM libro_autor AS la JOIN autores AS a ON a.id = la.autor_id
     WHERE la.libro_id = l.id) AS autores,
    count(e.id) AS ejemplares,
    count(e.id) - count(p.id) AS disponibles
FROM libros AS l
LEFT JOIN ejemplares AS e ON e.libro_id = l.id
LEFT JOIN prestamos  AS p ON p.ejemplar_id = e.id AND p.devuelto IS NULL
GROUP BY l.id
ORDER BY l.titulo;
```

| titulo | autores | ejemplares | disponibles |
|---|---|---|---|
| Buenos presagios | Gaiman, Pratchett | 2 | 1 |
| Rayuela | Cortázar | 1 | 0 |

Los autores se calculan aparte: con otro `JOIN`, los dos de «Buenos presagios» duplicarían los
ejemplares.

## 6. Para seguir

1. Añade las reservas de un libro que está prestado.
2. Impide que un socio tenga más de tres préstamos activos, con un disparador.
3. Crea una vista con los préstamos activos y úsala en las consultas.
4. Haz un informe con los libros más prestados de cada mes.
