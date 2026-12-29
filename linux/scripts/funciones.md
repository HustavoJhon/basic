# Argumentos y funciones

## Argumentos

```bash
#!/usr/bin/env bash
echo "programa: $0"
echo "primero: $1"
echo "cuántos: $#"
for x in "$@"; do echo "- $x"; done
```

```console
$ ./args.sh uno "dos tres"
programa: ./args.sh
primero: uno
cuántos: 2
- uno
- dos tres
```

| Se escribe | Es |
|---|---|
| `$1`, `$2`, `${10}` | Cada argumento |
| `$#` | Cuántos hay |
| `"$@"` | Todos, sin partir los que tienen espacios |
| `$?` | El resultado del último comando |
| `$$` | El PID del script |

Comprueba siempre lo que recibes, y manda los errores a `stderr`:

```bash
#!/usr/bin/env bash
if (( $# != 1 )); then
    echo "uso: $0 número" >&2
    exit 2
fi
echo $(( $1 * 2 ))
```

```console
$ ./doble.sh 21
42
$ ./doble.sh
uso: ./doble.sh número
$ echo $?
2
```

`exit 0` es éxito; cualquier otro número, hasta 255, es un error. Es lo que miran `&&` y `if`.

## Opciones

```bash
#!/usr/bin/env bash
detalle=no
salida=resultado.txt
while getopts "vo:" opcion; do
    case $opcion in
        v) detalle=sí ;;
        o) salida=$OPTARG ;;
        *) echo "uso: $0 [-v] [-o archivo] nombre" >&2; exit 2 ;;
    esac
done
shift $((OPTIND - 1))
echo "detalle=$detalle salida=$salida nombre=$1"
```

```console
$ ./opciones.sh -v -o otra.txt ana
detalle=sí salida=otra.txt nombre=ana
$ ./opciones.sh ana
detalle=no salida=resultado.txt nombre=ana
```

Los `:` de `"vo:"` indican que `-o` lleva un valor. `shift` descarta los argumentos ya leídos.

## Funciones

```bash
#!/usr/bin/env bash
mayusculas() {
    local texto=$1
    echo "${texto^^}"
}

es_numero() {
    [[ $1 =~ ^[0-9]+$ ]]
}

grito=$(mayusculas "hola")
echo "$grito"
if es_numero 42; then echo "42 es un número"; fi
es_numero abc || echo "abc no lo es"
```

```console
$ ./funciones.sh
HOLA
42 es un número
abc no lo es
```

- Los argumentos se reciben igual: `$1`, `$2`…
- **`local`** evita cambiar una variable de fuera. Úsalo siempre.
- Una función devuelve **texto** con `echo` y se recoge con `$(…)`. `return` solo da un número de
  0 a 255, para decir si ha ido bien.

## Repartir en archivos

`source comunes.sh` ejecuta otro archivo en la misma shell, así que sus funciones quedan
disponibles.

Sigue con [Texto y listas en Bash](expansiones.md).
