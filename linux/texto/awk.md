# Columnas con `awk`

`awk` separa cada línea en columnas y ejecuta `condición { acción }`.

```console
$ awk '{ print $1, $4 }' acceso.log
10.0.0.5 200
10.0.0.9 200
10.0.0.5 401
10.0.0.7 404
$ awk '$4 >= 400' acceso.log
10.0.0.5 POST /login 401 128
10.0.0.7 GET /nada 404 64
$ awk '$4 >= 400 { print $3 }' acceso.log
/login
/nada
```

Sin acción, muestra la línea. Sin condición, actúa sobre todas.

| Variable | Es |
|---|---|
| `$1`, `$2`… | Las columnas |
| `$0` | La línea entera |
| `NF` | Cuántas columnas hay. `$NF` es la última |
| `NR` | Número de línea |
| `-F,` | Cambia el separador de entrada |

```console
$ awk -F, 'NR > 1 { print $NF }' ventas.csv
120
95
80
$ awk '/login/ { print NR ": " $0 }' acceso.log
3: 10.0.0.5 POST /login 401 128
```

## Sumar

`END` se ejecuta al terminar. Las variables empiezan valiendo 0:

```console
$ awk '{ total += $5 } END { print total }' acceso.log
21184
$ awk -F, 'NR > 1 { s += $3; n++ } END { if (n) printf "%.2f\n", s / n }' ventas.csv
98.33
```

## Agrupar

Un *array* con texto como clave equivale a `GROUP BY` en SQL:

```console
$ awk '{ n[$1]++ } END { for (ip in n) print n[ip], ip }' acceso.log | sort -rn
2 10.0.0.5
1 10.0.0.9
1 10.0.0.7
$ awk -F, 'NR > 1 { t[$2] += $3 } END { for (z in t) print z, t[z] }' ventas.csv | sort
norte 200
sur 95
```

El orden del `for … in` no está garantizado: por eso se añade `sort`.

## Con valores de fuera

```console
$ limite=100
$ awk -F, -v max="$limite" 'NR > 1 && $3 > max { print $1 }' ventas.csv
ana
```

`-v` es más seguro que meter la variable en el programa.

## ¿Cuál uso?

| Necesito | Herramienta |
|---|---|
| Líneas que contienen algo | `grep` |
| Cambiar un texto | `sed` |
| Columnas, cálculos o grupos | `awk` |
| JSON | `jq` |
| CSV con comillas o comas dentro | Python |

Sigue con [Encontrar archivos y actuar sobre ellos](find.md).
