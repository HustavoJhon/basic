# Cambiar la estructura: ALTER TABLE y migraciones

Una base de datos cambia con la aplicación, pero ya tiene datos que no se pueden perder.

## ALTER TABLE

```sql
ALTER TABLE clientes ADD COLUMN puntos INTEGER NOT NULL DEFAULT 0;
SELECT nombre, puntos FROM clientes WHERE id <= 2;
```

| nombre | puntos |
|---|---|
| Ana | 0 |
| Bruno | 0 |

Una columna `NOT NULL` nueva necesita un valor por defecto: las filas que ya existen deben tener
algo.

```sql
ALTER TABLE clientes RENAME COLUMN alta TO fecha_alta;
ALTER TABLE clientes DROP COLUMN puntos;
SELECT * FROM clientes WHERE id = 1;
```

| id | nombre | ciudad | correo | fecha_alta |
|---|---|---|---|---|
| 1 | Ana | Lima | ana@ejemplo.com | 2025-01-15 |

SQLite no puede cambiar el tipo de una columna ni añadir la mayoría de las restricciones. Hay
que crear una tabla nueva y copiar los datos:

```sql
BEGIN;
CREATE TABLE categorias_nueva (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL UNIQUE CHECK (length(nombre) >= 3)
);
INSERT INTO categorias_nueva SELECT id, nombre FROM categorias;
COMMIT;
SELECT count(*) AS copiadas FROM categorias_nueva;
```

| copiadas |
|---|
| 4 |

Después se borra la antigua y se cambia el nombre a la nueva. En PostgreSQL basta con
`ALTER TABLE … ALTER COLUMN … TYPE …` o `ADD CONSTRAINT`.

## Migraciones

Una **migración** es un archivo con un cambio. Se numeran, se guardan en Git y se aplican en
orden, una sola vez, en cada base de datos:

```text
migrations/
├── 0001_inicial.sql
├── 0002_puntos_de_cliente.sql
└── 0003_indice_de_pedidos.sql
```

Una tabla registra cuáles se han aplicado. Casi todos los frameworks incluyen una herramienta
para esto. BASIC, por ejemplo, tiene las suyas en `tui/migrations/`.

- No cambies una migración ya aplicada: escribe otra que la corrija.
- Pruébala con una copia de los datos reales, no solo con una base vacía.
- Haz una copia de seguridad antes de un cambio que borre algo.

## Cambiar sin parar el servicio

Mientras se despliega, conviven la versión antigua y la nueva de la aplicación. Renombrar una
columna de golpe rompe la antigua. Se hace por partes:

1. **Ampliar**: añadir la columna nueva, sin tocar la antigua.
2. **Copiar**: rellenarla y escribir en las dos.
3. **Cambiar**: leer solo de la nueva.
4. **Reducir**: borrar la antigua cuando nadie la use.

Sigue con [vistas y disparadores](vistas.md).
