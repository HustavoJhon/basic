# Crear, copiar, mover y borrar

```console
$ mkdir -p fotos/2024/verano
$ touch fotos/a.jpg fotos/b.jpg
$ ls fotos
2024
a.jpg
b.jpg
```

`mkdir -p` crea también los directorios intermedios y no se queja si ya existen. `touch` crea un
archivo vacío o actualiza su fecha.

## Copiar y mover

```console
$ cp fotos/a.jpg fotos/copia.jpg
$ cp -r fotos respaldo
$ mv fotos/b.jpg fotos/playa.jpg
$ mv fotos/playa.jpg fotos/2024/
$ ls -R fotos
fotos:
2024
a.jpg
copia.jpg

fotos/2024:
playa.jpg
verano

fotos/2024/verano:
```

| Comando | Hace |
|---|---|
| `cp a b` | Copia el archivo `a` como `b` |
| `cp a b dir/` | Copia varios dentro de `dir` |
| `cp -r dir otro` | Copia un directorio entero |
| `cp -a dir otro` | Además conserva permisos y fechas |
| `mv a b` | Cambia el nombre |
| `mv a dir/` | Lo mueve dentro de `dir` |

`cp` y `mv` **reemplazan sin preguntar** si el destino existe. Con `-i` preguntan y con `-n` no
reemplazan.

La barra final ayuda: `mv foto.jpg copias/` falla si `copias` no existe; sin la barra, cambiaría
el nombre de la foto.

## Borrar

```console
$ rm fotos/copia.jpg
$ rm fotos
rm: cannot remove 'fotos': Is a directory
$ rm -r respaldo
$ ls
fotos
```

No hay papelera: lo borrado no vuelve. Antes de un `rm` con comodines, prueba el mismo patrón con
`ls`.

| Comando | Borra |
|---|---|
| `rm archivo` | Un archivo |
| `rmdir dir` | Un directorio, solo si está vacío |
| `rm -r dir` | Un directorio y todo su contenido |
| `rm -i …` | Preguntando cada vez |

`-f` elimina las preguntas y oculta los errores: no lo uses por costumbre.

## Enlaces

Un **enlace simbólico** es un archivo que apunta a una ruta.

```console
$ echo versión 2 > programa-2
$ ln -s programa-2 programa
$ cat programa
versión 2
$ readlink programa
programa-2
$ rm programa-2
$ cat programa
cat: programa: No such file or directory
```

Si el destino desaparece, el enlace queda roto. Un **enlace duro**, `ln a b`, es distinto: son dos
nombres para los mismos datos, que siguen existiendo mientras quede un nombre. No funciona entre
discos ni con directorios.

## Nombres que complican

```console
$ touch -- -raro.txt "con espacio.txt"
$ ls
-raro.txt
con espacio.txt
fotos
programa
$ rm -- -raro.txt
$ rm "con espacio.txt"
```

`--` indica que ya no hay más opciones.

Sigue con [Comodines y comillas](comodines.md).
