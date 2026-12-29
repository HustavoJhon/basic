# Comodines y comillas

Antes de ejecutar un comando, la shell transforma la línea. Entenderlo evita la mayoría de los
sustos.

## Comodines

```console
$ ls *.jpg
foto1.jpg
foto10.jpg
foto2.jpg
$ ls foto?.jpg
foto1.jpg
foto2.jpg
$ ls foto[12].jpg
foto1.jpg
foto2.jpg
```

| Patrón | Encaja con |
|---|---|
| `*` | Cualquier texto, también vacío |
| `?` | Un carácter |
| `[abc]`, `[0-9]` | Uno de esos |
| `[!0-9]` | Uno que no sea esos |

Los nombres los sustituye **la shell**, no el programa. Con `echo` ves lo que recibirá:

```console
$ echo rm *.jpg
rm foto1.jpg foto10.jpg foto2.jpg
$ echo *.png
*.png
```

Si nada encaja, el patrón se queda como está. `*` no incluye los archivos ocultos.

## Llaves

Generan textos, existan o no los archivos:

```console
$ echo {enero,febrero}.txt
enero.txt febrero.txt
$ echo dia-{1..4}
dia-1 dia-2 dia-3 dia-4
$ mkdir -p proyecto/{src,tests,docs}
$ ls proyecto
docs
src
tests
```

`cp config.toml{,.bak}` es un atajo de `cp config.toml config.toml.bak`.

## Comillas

| Forma | Qué se sustituye dentro |
|---|---|
| Sin comillas | Todo, y además se separa por espacios |
| `"dobles"` | Variables y `$(…)`, pero no comodines |
| `'simples'` | Nada |
| `\` | Quita el significado al carácter siguiente |

```console
$ nombre="Ana López"
$ echo "Hola, $nombre. Hay *.jpg"
Hola, Ana López. Hay *.jpg
$ echo 'Hola, $nombre'
Hola, $nombre
$ echo "Cuesta 5 \$"
Cuesta 5 $
```

## Por qué importan

```console
$ archivo="mis notas.txt"
$ ls $archivo
ls: cannot access 'mis': No such file or directory
notas.txt
$ ls "$archivo"
mis notas.txt
```

Sin comillas, el nombre se partió en dos. Regla sencilla: **escribe siempre `"$variable"` con
comillas dobles**.

## Sustituir por la salida de otro comando

```console
$ echo "Hay $(ls *.jpg | wc -l) fotos"
Hay 3 fotos
```

Sigue con [Leer archivos](leer.md).
