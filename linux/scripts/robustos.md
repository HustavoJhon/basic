# Scripts que no fallan en silencio

Por defecto, si un comando falla, Bash **sigue** con el siguiente:

```bash
#!/usr/bin/env bash
cd /no/existe
echo "borraría los archivos de $PWD"
```

```console
$ ./peligro.sh
./peligro.sh: line 2: cd: /no/existe: No such file or directory
borraría los archivos de /home/ana
```

## Empieza así

```bash
#!/usr/bin/env bash
set -euo pipefail

cd /no/existe
echo "aquí no se llega"
```

```console
$ ./seguro.sh
./seguro.sh: line 4: cd: /no/existe: No such file or directory
$ echo $?
1
```

| Opción | Efecto |
|---|---|
| `-e` | Termina si un comando falla |
| `-u` | Usar una variable sin definir es un error |
| `-o pipefail` | Una tubería falla si falla cualquiera de sus partes |

`-u` evita desastres como `rm -rf "$DIR/"` con `DIR` mal escrita.

`-e` no es infalible: no actúa en la condición de un `if`, ni en lo que va antes de `&&` o `||`. Y
`(( n++ ))` cuenta como fallo si el resultado es 0; usa `n=$((n + 1))`. Si un comando puede fallar
sin importancia, dilo: `rm viejo.txt || true`.

## Limpiar siempre

`trap … EXIT` se ejecuta al salir, vaya bien o mal:

```bash
#!/usr/bin/env bash
set -euo pipefail

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"; echo "limpio"' EXIT

echo datos > "$tmp/a.txt"
wc -l < "$tmp/a.txt"
false
echo "aquí no se llega"
```

```console
$ ./temporal.sh
1
limpio
```

`mktemp` crea un nombre único: dos ejecuciones a la vez no se estorban.

## Mensajes y errores

```bash
#!/usr/bin/env bash
set -euo pipefail

error() { echo "error: $*" >&2; exit 1; }

[[ -r ${1:-} ]] || error "no puedo leer «${1:-}»"
command -v awk > /dev/null || error "falta awk"
echo "todo listo"
```

```console
$ ./error.sh
error: no puedo leer «»
$ ./error.sh error.sh
todo listo
```

## Escribir sin dejar archivos a medias

Escribe en un temporal del mismo directorio y cámbiale el nombre al final. `mv` es instantáneo,
así que nadie verá el archivo incompleto:

```bash
generar > datos.json.tmp && mv datos.json.tmp datos.json
```

## Repetible

Un buen script se puede ejecutar dos veces sin estropear nada: `mkdir -p`, `ln -sfn`, `rm -f`. Eso
se llama ser **idempotente**.

## Revisar

- `bash -n script.sh`: comprueba la sintaxis sin ejecutar.
- `bash -x script.sh`: muestra cada comando antes de ejecutarlo.
- [ShellCheck](https://www.shellcheck.net/): detecta comillas que faltan y errores típicos. Úsalo
  siempre.

¿Más de cien líneas, o necesitas estructuras de datos? Es buen momento para pasar a Python.

Sigue con [Instalar y actualizar programas](../sistema/paquetes.md).
