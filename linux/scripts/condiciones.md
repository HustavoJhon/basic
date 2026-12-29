# Condiciones

`if` ejecuta un comando y mira si ha ido bien. No necesita paréntesis ni comparar con 0:

```console
$ if grep -q ERROR app.log; then echo "hay errores"; else echo "todo bien"; fi
hay errores
```

## `[[ ]]`

Es un comando que comprueba condiciones. Los **espacios** son obligatorios.

```bash
#!/usr/bin/env bash
archivo=$1

if [[ -z $archivo ]]; then
    echo "Falta el archivo"
elif [[ -d $archivo ]]; then
    echo "$archivo es un directorio"
elif [[ -f $archivo && -s $archivo ]]; then
    echo "$archivo tiene contenido"
else
    echo "$archivo no existe o está vacío"
fi
```

```console
$ ./revisar.sh
Falta el archivo
$ ./revisar.sh copias
copias es un directorio
$ ./revisar.sh app.log
app.log tiene contenido
$ ./revisar.sh nada
nada no existe o está vacío
```

| Comprueba | Es verdadero si… |
|---|---|
| `-e f` | Existe |
| `-f f` / `-d f` | Es un archivo / un directorio |
| `-s f` | Existe y no está vacío |
| `-r f`, `-w f`, `-x f` | Se puede leer, escribir, ejecutar |
| `-z "$x"` / `-n "$x"` | El texto está vacío / no lo está |
| `$a == $b`, `$a != $b` | Comparan textos |
| `$a == *.txt` | Encaja con un comodín |
| `$a =~ ^[0-9]+$` | Encaja con una expresión regular |

Se combinan con `&&`, `||` y `!`.

## Números

Dentro de `[[ ]]`, `<` compara **textos**. Para números usa `(( ))`:

```console
$ a=9; b=10
$ [[ $a > $b ]] && echo "como texto, 9 va después que 10"
como texto, 9 va después que 10
$ if (( a < b )); then echo "como número, 9 es menor"; fi
como número, 9 es menor
```

También existen `-eq`, `-ne`, `-lt`, `-le`, `-gt` y `-ge` dentro de `[[ ]]`: `[[ $a -lt $b ]]`.

## `case`

Más claro que muchos `elif`:

```bash
#!/usr/bin/env bash
case $1 in
    *.jpg | *.png) echo "imagen" ;;
    *.txt) echo "texto" ;;
    "") echo "uso: $0 archivo" ;;
    *) echo "no lo conozco" ;;
esac
```

```console
$ ./abrir.sh foto.png
imagen
$ ./abrir.sh datos.bin
no lo conozco
```

## Atajos

`a && b || c` no es un `if`: si `a` va bien pero `b` falla, también se ejecuta `c`. Para algo más
que un mensaje, escribe el `if`.

## `[ ]`

Es la forma antigua, válida en cualquier shell. Exige comillas en las variables:
`[ "$a" = "$b" ]`. En Bash, usa `[[ ]]`.

Sigue con [Bucles](bucles.md).
