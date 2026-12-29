# Cambiar texto con `sed`

`sed` aplica órdenes a cada línea. La más usada es sustituir: `s/buscar/poner/`.

```console
$ echo "uno dos uno" | sed 's/uno/1/'
1 dos uno
$ echo "uno dos uno" | sed 's/uno/1/g'
1 dos 1
$ sed 's/^puerto=.*/puerto=9000/' app.conf
# servidor
puerto=9000
host=localhost

# registro
nivel=info
```

Sin `g`, solo cambia la primera aparición de cada línea.

## Guardar los cambios

`sed` escribe en la pantalla y no toca el archivo. Con `-i` lo modifica; con `-i.bak` guarda antes
una copia:

```console
$ sed -i.bak 's/8080/9000/' app.conf
$ grep puerto app.conf app.conf.bak
app.conf:puerto=9000
app.conf.bak:puerto=8080
```

Pruébalo siempre primero sin `-i`.

## Elegir líneas

```console
$ sed -n '2,3p' app.conf
puerto=9000
host=localhost
$ sed '/^#/d; /^$/d' app.conf
puerto=9000
host=localhost
nivel=info
$ sed '/^nivel/s/info/debug/' app.conf | tail -n 1
nivel=debug
```

| Orden | Hace |
|---|---|
| `3d`, `2,5d` | Borra líneas por número |
| `/patrón/d` | Borra las que encajan |
| `-n '/patrón/p'` | Muestra solo las que encajan |
| `/patrón/s/a/b/` | Sustituye solo en ellas |
| `$` | La última línea |
| `3i texto`, `3a texto` | Inserta antes o después de la 3 |

## Grupos

Con `-E`, los paréntesis guardan lo encontrado, que se usa como `\1`, `\2`… `&` es todo.

```console
$ echo "2024-05-17" | sed -E 's/([0-9]+)-([0-9]+)-([0-9]+)/\3\/\2\/\1/'
17/05/2024
$ echo "ana lopez" | sed -E 's/\w+/[&]/g'
[ana] [lopez]
```

Si el texto lleva barras, cambia el separador: `s|/usr/local|/opt|`.

## Con variables

Las comillas simples impiden que se vea la variable; usa dobles:

```console
$ puerto=7000
$ sed "s/^puerto=.*/puerto=$puerto/" app.conf | grep puerto
puerto=7000
```

Si la variable puede contener `/` o `&`, `sed` lo interpretará como parte de la orden.

## Diferencia entre sistemas

En macOS y BSD, `-i` exige un argumento: `sed -i '' 's/a/b/' f`. La forma `-i.bak` funciona en
todos.

Sigue con [Columnas con `awk`](awk.md).
