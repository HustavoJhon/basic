# Proyecto: copias de seguridad con versiones

Un script que guarda una copia por fecha, comprueba que se puede leer y borra las antiguas.

## Qué debe cumplir

- Si algo falla, no deja una copia a medias que parezca buena.
- No borra las antiguas hasta tener la nueva.
- Se puede programar: sin preguntas y con un código de salida correcto.

```bash
#!/usr/bin/env bash
# Guarda una copia comprimida de un directorio y conserva las últimas.
# Uso: copia.sh origen destino [cuántas]
set -euo pipefail

error() { echo "copia: $*" >&2; exit 1; }

(( $# == 2 || $# == 3 )) || error "uso: $0 origen destino [cuántas]"
origen=${1%/}
destino=${2%/}
conservar=${3:-7}

[[ -d $origen ]] || error "no existe $origen"
[[ $conservar =~ ^[1-9][0-9]*$ ]] || error "«$conservar» no es un número válido"
mkdir -p "$destino"

exec 9> "$destino/.cerrojo"
flock -n 9 || error "ya hay otra copia en marcha"

nombre=$(basename "$origen")
final="$destino/$nombre-${FECHA:-$(date +%Y%m%d-%H%M%S)}.tar.gz"
[[ ! -e $final ]] || error "ya existe $final"

umask 077
temporal=$(mktemp "$destino/.copia.XXXXXX")
trap 'rm -f "$temporal"' EXIT

tar -czf "$temporal" -C "$(dirname "$origen")" "$nombre"
gzip -t "$temporal"
mv "$temporal" "$final"
echo "creada $(basename "$final")"

# El nombre lleva la fecha: el orden alfabético es el cronológico.
copias=("$destino/$nombre"-[0-9]*.tar.gz)
sobran=$(( ${#copias[@]} - conservar ))
for (( i = 0; i < sobran; i++ )); do
    rm -- "${copias[i]}"
    echo "borrada $(basename "${copias[i]}")"
done
```

## Probarlo

```console
$ for dia in 15 16 17; do FECHA=202405$dia ./copia.sh docs copias 2; done
creada docs-20240515.tar.gz
creada docs-20240516.tar.gz
creada docs-20240517.tar.gz
borrada docs-20240515.tar.gz
$ ls copias
docs-20240516.tar.gz
docs-20240517.tar.gz
$ ./copia.sh nada copias
copia: no existe nada
$ echo $?
1
```

La variable `FECHA` solo existe para poder probarlo sin esperar días.

## Restaurar

La parte que nadie prueba:

```console
$ mkdir prueba
$ tar -xzf copias/docs-20240517.tar.gz -C prueba
$ diff -r docs prueba/docs && echo "la copia es buena"
la copia es buena
```

## Por qué está así

| Decisión | Motivo |
|---|---|
| Escribir en un temporal y usar `mv` | La copia aparece completa o no aparece |
| `gzip -t` | Detecta un archivo dañado antes de borrar otros |
| `flock` | Dos ejecuciones a la vez no se pisan |
| `umask 077` | Solo tú puedes leer las copias |
| Borrar al final | Si la nueva falla, `set -e` termina antes |

## Programarlo

Con el temporizador de [Programar tareas](../sistema/programar.md) y esta línea:

```ini
ExecStart=/home/ana/bin/copia.sh /home/ana/documentos /mnt/copia 14
```

Lo que imprime queda en `journalctl --user -u copia`, y si falla aparece en
`systemctl --user --failed`.

## Amplíalo

1. Envía la copia a otro equipo con `rsync`. Una copia en el mismo disco no protege si se rompe.
2. Cífrala con `gpg` antes de sacarla de casa.
3. Avisa si falla, con `OnFailure=` en el servicio.

Para algo más completo, usa `restic` o `borg`: solo guardan lo que cambia.
