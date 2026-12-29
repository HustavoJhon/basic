# Proyecto: analizar un registro web

Vamos a crear una herramienta que resume el registro de un servidor: peticiones, errores y
direcciones sospechosas.

## 1. Conocer los datos

```console
$ head -n 2 acceso.log
10.0.0.5 - - [17/May/2024:10:00:01 +0000] "GET / HTTP/1.1" 200 512
10.0.0.9 - - [17/May/2024:10:00:03 +0000] "GET /fotos/playa.jpg HTTP/1.1" 200 20480
$ awk 'NR == 1 { for (i = 1; i <= NF; i++) print i, $i }' acceso.log
1 10.0.0.5
2 -
3 -
4 [17/May/2024:10:00:01
5 +0000]
6 "GET
7 /
8 HTTP/1.1"
9 200
10 512
```

Ya sabemos las columnas: 1 la IP, 4 la fecha, 7 la ruta, 9 el estado y 10 los bytes.

## 2. Responder cada pregunta suelta

```console
$ awk '{ n[$9]++ } END { for (e in n) print e, n[e] }' acceso.log | sort
200 3
401 3
500 1
$ awk '{ print substr($4, 14, 2) "h" }' acceso.log | sort | uniq -c
      5 10h
      2 11h
```

## 3. Unirlo en un script

```bash
#!/usr/bin/env bash
# Resume un registro de acceso.
# Uso: resumen.sh [-n intentos] archivo
set -euo pipefail

uso() { echo "uso: $0 [-n intentos] archivo" >&2; exit 2; }

intentos=3
while getopts "n:" opcion; do
    case $opcion in
        n) intentos=$OPTARG ;;
        *) uso ;;
    esac
done
shift $((OPTIND - 1))

(( $# == 1 )) || uso
archivo=$1
[[ -r $archivo ]] || { echo "no puedo leer $archivo" >&2; exit 1; }

titulo() { printf '\n== %s ==\n' "$1"; }

titulo "Resumen"
awk '{ bytes += $10; if ($9 >= 500) fallos++ }
     END { printf "%d peticiones, %d fallos, %.1f KB\n", NR, fallos, bytes / 1024 }' "$archivo"

titulo "Rutas más pedidas"
awk '{ print $7 }' "$archivo" | sort | uniq -c | sort -k1,1nr -k2 | awk 'NR <= 3'

titulo "Accesos fallidos (desde $intentos)"
awk -v min="$intentos" '
    $9 == 401 { n[$1]++ }
    END { for (ip in n) if (n[ip] >= min) print ip, n[ip] }' "$archivo" | sort
```

```console
$ ./resumen.sh acceso.log

== Resumen ==
7 peticiones, 1 fallos, 21.4 KB

== Rutas más pedidas ==
      3 /login
      2 /
      1 /fotos/playa.jpg

== Accesos fallidos (desde 3) ==
203.0.113.7 3
$ ./resumen.sh -n 5 acceso.log | tail -n 1
== Accesos fallidos (desde 5) ==
$ ./resumen.sh nada.log
no puedo leer nada.log
```

## Por qué está así

- Comprueba los argumentos y manda los errores a `stderr`.
- Cada bloque es una de las órdenes que ya habíamos probado.
- Se usa `awk 'NR <= 3'` y no `head -n 3`: `head` cierra la tubería antes de tiempo y, con
  `pipefail`, `sort` podría hacer fallar el script si hay muchos datos.
- Lee el archivo una vez por apartado. Es claro y suficiente; con archivos enormes se haría todo
  en un solo `awk`.

## Amplíalo

1. Admite archivos comprimidos: `zcat -f` lee los dos tipos.
2. Añade `-d` para elegir una fecha.
3. Prográmalo cada noche con un temporizador.

Sigue con [Proyecto: copias de seguridad con versiones](copias_seguridad.md).
