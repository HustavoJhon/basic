# Ordenar, contar y recortar

Pequeños programas que leen líneas y escriben líneas. Se combinan con tuberías.

## `sort`

```console
$ sort ventas.csv
ana,norte,120
eva,norte,1040
leo,sur,30
leo,sur,95
$ sort -t, -k3,3 -n ventas.csv
leo,sur,30
leo,sur,95
ana,norte,120
eva,norte,1040
$ sort -t, -k2,2 -k3,3rn ventas.csv
eva,norte,1040
ana,norte,120
leo,sur,95
leo,sur,30
```

`-t,` indica el separador y `-k3,3` la columna. Sin `-n` compara texto, y entonces `1040` va antes
que `95`.

| Opción | Orden |
|---|---|
| `-n` | Numérico |
| `-r` | Inverso |
| `-h` | Tamaños como `2K` y `1G` |
| `-V` | Versiones: `v9` antes que `v10` |
| `-u` | Sin repetidos |

## `uniq`

Solo ve repetidos **seguidos**: casi siempre va después de `sort`.

```console
$ cut -d, -f1 ventas.csv | sort | uniq -c
      1 ana
      1 eva
      2 leo
$ cut -d, -f1 ventas.csv | sort | uniq -d
leo
```

`-c` cuenta y `-d` muestra solo los repetidos.

## `cut`

```console
$ cut -d, -f1,3 ventas.csv
ana,120
leo,95
eva,1040
leo,30
$ echo 2024-05-17 | cut -c1-4
2024
```

`cut` parte por **un** carácter exacto. Si las columnas están separadas por varios espacios, usa
`awk`.

## `tr`

Cambia o quita caracteres, no palabras:

```console
$ echo "Hola Mundo" | tr 'a-z' 'A-Z'
HOLA MUNDO
$ echo "a  b   c" | tr -s ' '
a b c
$ echo "tel: 600-11-22" | tr -cd '0-9\n'
6001122
$ echo a,b,c | tr ',' '\n'
a
b
c
```

`-s` junta repetidos, `-d` borra y `-c` invierte el conjunto. `tr` trabaja byte a byte: no sirve
para la ñ ni las tildes.

## Contar y unir

```console
$ wc -l ventas.csv
4 ventas.csv
$ wc -w <<< "uno dos tres"
3
$ seq 5 | paste -sd+
1+2+3+4+5
$ paste -d, <(cut -d, -f1 ventas.csv) <(cut -d, -f3 ventas.csv)
ana,120
leo,95
eva,1040
leo,30
```

`<(comando)` hace pasar la salida de un comando por un archivo.

## Comparar dos listas

```console
$ printf 'ana\neva\n' > a; printf 'ana\nleo\n' > b
$ comm -12 a b
ana
$ comm -23 a b
eva
```

`-12` da lo que está en las dos y `-23`, lo que solo está en la primera. Las listas deben estar
ordenadas.

## La receta que más se repite

«Los valores más frecuentes»:

```bash
… | sort | uniq -c | sort -rn | head
```

Sigue con [Cambiar texto con `sed`](sed.md).
