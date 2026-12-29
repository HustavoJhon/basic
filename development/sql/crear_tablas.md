# Crear tablas y restricciones

`CREATE TABLE` define las columnas, sus tipos y las reglas que deben cumplir.

```sql
CREATE TABLE libros (
    id      INTEGER PRIMARY KEY,
    titulo  TEXT NOT NULL,
    isbn    TEXT NOT NULL UNIQUE,
    paginas INTEGER CHECK (paginas > 0),
    estado  TEXT NOT NULL DEFAULT 'disponible'
        CHECK (estado IN ('disponible', 'prestado'))
);

INSERT INTO libros (titulo, isbn, paginas) VALUES ('Rayuela', '978-1', 600);
SELECT * FROM libros;
```

| id | titulo | isbn | paginas | estado |
|---|---|---|---|---|
| 1 | Rayuela | 978-1 | 600 | disponible |

## Restricciones

| Restricción | Garantiza |
|---|---|
| `PRIMARY KEY` | identifica la fila: única y no nula |
| `NOT NULL` | siempre hay un valor |
| `UNIQUE` | no se repite |
| `CHECK (…)` | se cumple una condición |
| `DEFAULT valor` | qué poner si no se indica |
| `REFERENCES tabla` | existe en la otra tabla |

La aplicación también valida, pero la base de datos es la última barrera: vale para todos los
programas, los scripts y las correcciones a mano.

```sql
INSERT INTO libros (titulo, isbn, paginas) VALUES ('Ficciones', '978-2', 0);
```

```text
Error: CHECK constraint failed: paginas > 0
```

## CHECK y UNIQUE dejan pasar NULL

Una condición desconocida no se considera incumplida, y dos nulos no se consideran iguales:

```sql
INSERT INTO libros (titulo, isbn, paginas) VALUES ('Sin datos', '978-3', NULL);
SELECT titulo, paginas FROM libros;
```

| titulo | paginas |
|---|---|
| Rayuela | 600 |
| Sin datos | `NULL` |

Si el dato es obligatorio, añade `NOT NULL`.

## Restricciones de varias columnas

Van al final y pueden llevar nombre, que aparece en el mensaje de error:

```sql
CREATE TABLE reservas (
    sala   TEXT NOT NULL,
    dia    TEXT NOT NULL,
    inicio INTEGER NOT NULL,
    fin    INTEGER NOT NULL,
    PRIMARY KEY (sala, dia, inicio),
    CONSTRAINT horario_valido CHECK (inicio < fin)
);
INSERT INTO reservas VALUES ('A', '2026-05-01', 12, 10);
```

```text
Error: CHECK constraint failed: horario_valido
```

`PRIMARY KEY (sala, dia, inicio)` permite repetir la sala, pero no las tres cosas a la vez.

## Claves automáticas

En SQLite, `INTEGER PRIMARY KEY` se numera sola. En PostgreSQL:

```postgresql
CREATE TABLE notas (
    id    bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    texto text NOT NULL,
    creada timestamptz NOT NULL DEFAULT now()
);
```

## Nombres

Elige un estilo y mantenlo. Aquí: minúsculas, sin tildes ni espacios, `snake_case`, tablas en
plural y claves foráneas acabadas en `_id`. Evita palabras de SQL como `order` o `user`.

`CREATE TABLE IF NOT EXISTS` no falla si ya existe, pero tampoco comprueba que sea igual.
`DROP TABLE` la borra con todos sus datos.

Sigue con [relaciones y claves foráneas](relaciones.md).
