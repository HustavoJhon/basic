# Texto y listas en Bash

Bash puede hacer muchos cambios sin llamar a `sed` ni a `cut`.

## Cortar rutas y textos

```console
$ ruta=/home/ana/fotos/playa.jpg
$ echo "${ruta##*/}"
playa.jpg
$ echo "${ruta%/*}"
/home/ana/fotos
$ echo "${ruta%.jpg}.png"
/home/ana/fotos/playa.png
$ echo "${#ruta}"
25
```

| Se escribe | Hace |
|---|---|
| `${v#patrón}` / `${v##patrón}` | Quita por delante, lo menos o lo más posible |
| `${v%patrón}` / `${v%%patrón}` | Quita por detrás |
| `${v/a/b}` / `${v//a/b}` | Cambia la primera, o todas |
| `${v:0:3}` | Desde 0, tres caracteres |
| `${v^^}` / `${v,,}` | A mayúsculas / a minúsculas |
| `${#v}` | Longitud |

Un truco para recordarlo: en el teclado, `#` está antes que `$` y `%`, después.

```console
$ f="informe final.tar.gz"
$ echo "${f%%.*} | ${f#*.}"
informe final | tar.gz
$ echo "${f// /_}"
informe_final.tar.gz
$ echo "${f:0:7}"
informe
```

## Valores por defecto

```console
$ unset puerto
$ echo "${puerto:-8080}"
8080
$ echo "${puerto:=3000} $puerto"
3000 3000
$ bash -c ': "${CLAVE:?falta la variable CLAVE}"; echo sigue'
bash: line 1: CLAVE: falta la variable CLAVE
```

`:-` usa otro valor, `:=` además lo guarda y `:?` detiene el script con un mensaje.

## Listas

```console
$ frutas=(pera "uva negra" kiwi)
$ frutas+=(higo)
$ echo "${frutas[1]}, de ${#frutas[@]}"
uva negra, de 4
$ for f in "${frutas[@]}"; do echo "- $f"; done
- pera
- uva negra
- kiwi
- higo
```

Las comillas de `"${frutas[@]}"` conservan los elementos con espacios.

Son la forma correcta de preparar los argumentos de un comando:

```console
$ opciones=(-l --human-readable)
$ [[ -d /tmp ]] && opciones+=(-d /tmp)
$ echo ls "${opciones[@]}"
ls -l --human-readable -d /tmp
```

Para guardar líneas en una lista: `mapfile -t lineas < archivo`.

## Diccionarios

```console
$ declare -A edad=([ana]=30 [leo]=41)
$ edad[eva]=25
$ echo "${edad[leo]}"
41
$ for n in "${!edad[@]}"; do echo "$n ${edad[$n]}"; done | sort
ana 30
eva 25
leo 41
```

`${!edad[@]}` da las claves, sin un orden garantizado.

## `printf`

Más fiable que `echo` para dar formato:

```console
$ printf '%-8s|%5d|%6.2f\n' pera 3 1.5
pera    |    3|  1.50
$ printf '%03d\n' 7
007
$ printf -- '- %s\n' uno dos
- uno
- dos
```

El formato se repite mientras queden argumentos.

Sigue con [Scripts que no fallan en silencio](robustos.md).
