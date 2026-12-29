# Buscar con `grep`

`grep` muestra las líneas que encajan con un patrón.

```console
$ grep ERROR app.log
2024-05-01 ERROR sin conexión con 10.0.0.5
$ grep -i error app.log
2024-05-01 ERROR sin conexión con 10.0.0.5
2024-05-02 error al leer config.toml
$ grep -c INFO app.log
2
$ grep -n fin app.log
5:2024-05-03 INFO  fin
```

| Opción | Efecto |
|---|---|
| `-i` | Ignora mayúsculas |
| `-v` | Las que **no** encajan |
| `-n` | Con número de línea |
| `-c` | Cuenta líneas |
| `-r` | Busca en un directorio |
| `-l` | Solo nombres de archivo |
| `-w` | Palabras completas |
| `-o` | Solo el trozo que encaja |
| `-A 2`, `-B 2`, `-C 2` | Con líneas de después, antes o ambas |
| `-q` | Sin salida: solo el resultado, para scripts |

```console
$ grep -rn TODO src
src/a.js:1:let url = "a.com"; // TODO: leer de config
$ grep -rl console src
src/b.js
```

## Expresiones regulares

Usa `-E` y comillas **simples**, para que la shell no toque el patrón.

| Patrón | Encaja con |
|---|---|
| `^` / `$` | Principio / final de la línea |
| `.` | Cualquier carácter |
| `[0-9]` | Un dígito |
| `x*`, `x+`, `x?` | Cero o más, una o más, cero o una |
| `x{2,4}` | De dos a cuatro |
| `a\|b` | Una u otra |
| `( )` | Agrupa |
| `\.` | Un punto de verdad |

```console
$ grep -E '^2024-05-0[23]' app.log
2024-05-02 AVISO disco al 81%
2024-05-02 error al leer config.toml
2024-05-03 INFO  fin
$ grep -E 'ERROR|AVISO' app.log
2024-05-01 ERROR sin conexión con 10.0.0.5
2024-05-02 AVISO disco al 81%
$ grep -oE '[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+' app.log
10.0.0.5
$ grep -oE '[0-9]+%' app.log
81%
```

## No confundir con los comodines

En `ls *.txt`, `*` es «cualquier texto». En una expresión regular, `*` repite **lo anterior**, así
que «cualquier texto» es `.*`.

## Buscar un texto tal cual

`-F` desactiva los símbolos especiales, útil si el texto tiene puntos o asteriscos:

```console
$ echo 'a.b' > t; echo 'axb' >> t
$ grep -c 'a.b' t
2
$ grep -cF 'a.b' t
1
```

## Resultado

`grep` devuelve 0 si encuentra algo y 1 si no. En un script: `if grep -q ERROR app.log; then …`.

Sigue con [Ordenar, contar y recortar](filtros.md).
