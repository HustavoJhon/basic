# Encontrar archivos y actuar sobre ellos

`find` recorre un directorio y sus subdirectorios:

```console
$ find web -name '*.html'
web/index.html
web/node_modules/x/x.html
$ find web -type d
web
web/node_modules
web/node_modules/x
web/img
$ find web -name '*.log' -mtime +30
web/viejo.log
$ find web -type f -size +2k
web/img/logo.png
```

Las comillas de `'*.html'` son necesarias: el patrón es para `find`, no para la shell.

| Condición | Encuentra |
|---|---|
| `-name`, `-iname` | Por nombre, con o sin mayúsculas |
| `-type f`, `d`, `l` | Archivos, directorios o enlaces |
| `-size +10M` | Mayores de 10 MB |
| `-mtime -7`, `+30` | Modificados hace menos de 7 días o más de 30 |
| `-empty` | Vacíos |
| `-maxdepth 1` | Sin bajar más niveles |
| `-perm -002` | Que cualquiera puede modificar |

Las condiciones se suman. `!` niega y `-o` es «o».

## Saltarse un directorio

```console
$ find web -name node_modules -prune -o -name '*.html' -print
web/index.html
```

## Hacer algo con cada uno

```console
$ find web -name '*.png' -exec ls -s {} +
4 web/img/logo.png
4 web/img/mi foto.png
```

`{}` es el archivo. Con `+` se pasan todos juntos; con `\;` se ejecuta una vez por archivo.

Para borrar está `-delete`. Ponlo **al final** y mira antes el resultado sin él: las condiciones
se aplican en orden, y si va el primero lo borra todo.

```console
$ find web -name '*.log' -mtime +30 -delete
$ ls web
img
index.html
node_modules
nuevo.log
```

## `xargs`

Convierte líneas en argumentos:

```console
$ echo "uno dos tres" | xargs -n 1 echo elemento
elemento uno
elemento dos
elemento tres
$ find web -name '*.png' -print0 | xargs -0 wc -c
3000 web/img/logo.png
   2 web/img/mi foto.png
3002 total
```

`-print0` y `-0` separan con un carácter nulo. Sin ellos, `mi foto.png` se partiría en dos.

`xargs -P 4` reparte el trabajo entre cuatro procesos.

## Otras formas de buscar

- `command -v git`: dónde está un programa.
- `locate nombre`: instantáneo, porque consulta un índice que puede no estar al día.
- `fd` y `rg` (ripgrep): alternativas modernas, más rápidas, que respetan `.gitignore`.

Sigue con [Usuarios, grupos y `sudo`](../sistema/usuarios.md).
