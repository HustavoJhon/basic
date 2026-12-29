# Seguridad en SQL

## Inyección SQL

Ocurre cuando un programa construye la consulta pegando textos que escribe el usuario:

```python
# MAL
consulta = "SELECT * FROM clientes WHERE nombre = '" + nombre + "'"
```

Si alguien escribe `' OR '1'='1`, la condición pasa a ser siempre cierta y salen todos los
clientes:

```sql
SELECT count(*) AS filas FROM clientes WHERE nombre = '' OR '1'='1';
```

| filas |
|---|
| 8 |

Con otros textos se pueden leer contraseñas o borrar tablas. Es una de las vulnerabilidades más
conocidas y se evita del todo con **parámetros**:

```python
import sqlite3

conexion = sqlite3.connect("tienda.db")
nombre = "' OR '1'='1"
filas = conexion.execute("SELECT * FROM clientes WHERE nombre = ?", (nombre,)).fetchall()
print(len(filas))  # 0
```

La consulta y los datos viajan por separado, y el valor nunca se interpreta como SQL.

- Usa parámetros **siempre**, también con datos que ya están en tu base de datos.
- No escapes comillas a mano: siempre queda un caso sin cubrir.
- Los nombres de tablas y columnas no pueden ser parámetros. Si el usuario elige por qué columna
  ordenar, compara con una lista de nombres permitidos.
- Un ORM ya usa parámetros, salvo que escribas SQL a mano dentro de él.

## Permisos

Cada programa debe tener solo los permisos que necesita. Así un fallo hace menos daño:

```postgresql
CREATE ROLE informes LOGIN PASSWORD 'cambia-esto';
GRANT SELECT ON pedidos, lineas, productos TO informes;

CREATE ROLE tienda_web LOGIN PASSWORD 'cambia-esto-tambien';
GRANT SELECT, INSERT, UPDATE ON pedidos, lineas TO tienda_web;
REVOKE UPDATE ON lineas FROM tienda_web;
```

La aplicación no se conecta como administrador ni como dueña de las tablas. SQLite no tiene
usuarios: su permiso es el del archivo.

## Contraseñas de usuarios

Nunca se guardan tal cual ni con un hash rápido como MD5 o SHA-256. Se usa una función pensada para
ello, como Argon2 o bcrypt, desde la aplicación.

## Copias de seguridad

Una réplica no es una copia: repite también los borrados.

```bash
sqlite3 tienda.db ".backup copia.db"    # SQLite, aunque esté en uso
pg_dump -Fc tienda > tienda.dump         # PostgreSQL
pg_restore -d tienda_nueva tienda.dump   # restaurar
```

- Automatízalas y guarda al menos una fuera del servidor.
- **Prueba a restaurarlas**. Una copia que nunca se ha restaurado es solo una esperanza.
- No subas a Git copias con datos reales, ni contraseñas de conexión.

Sigue con [De SQLite a PostgreSQL y MySQL](motores.md).
