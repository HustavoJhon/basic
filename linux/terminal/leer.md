# Leer archivos

| Comando | Para |
|---|---|
| `cat a` | Mostrar un archivo corto |
| `less a` | Leer uno largo, por páginas |
| `head -n 3 a` | Las primeras líneas |
| `tail -n 3 a` | Las últimas |
| `wc -l a` | Contar líneas |
| `file a` | Saber qué contiene |

```console
$ head -n 2 app.log
10:00 inicio
10:01 carga datos
$ tail -n 2 app.log
10:05 reintento
10:06 fin
$ wc -l app.log
7 app.log
```

## Un trozo del medio

```console
$ sed -n '3,4p' app.log
10:02 aviso: disco al 80 %
10:03 carga datos
$ tail -n +6 app.log
10:05 reintento
10:06 fin
```

`tail -n +6` significa «desde la línea 6».

## `less`

| Tecla | Efecto |
|---|---|
| `Espacio` / `b` | Página siguiente / anterior |
| `/texto` y `n` | Buscar y pasar al siguiente |
| `g` / `G` | Principio / final |
| `q` | Salir |

`man` usa el mismo visor, así que las teclas son las mismas.

## Seguir un archivo que crece

```bash
tail -f app.log      # muestra las líneas nuevas; se sale con Ctrl+C
tail -F app.log      # sigue también si el archivo se reemplaza
```

## Ver lo que no se ve

Un archivo creado en Windows termina las líneas con un carácter más, `\r`, y puede romper un
script:

```console
$ cat -A raro.txt
uno^Idos^M$
$ file app.log raro.txt datos.bin
app.log:   Unicode text, UTF-8 text
raro.txt:  ASCII text, with CRLF line terminators
datos.bin: data
```

`^I` es un tabulador, `^M` es `\r` y `$`, el final de la línea. Se arregla con
`sed -i 's/\r$//' raro.txt`.

No uses `cat` con archivos binarios: puede desordenar la terminal. Si ocurre, escribe `reset`.

## Comparar dos archivos

```console
$ sed 's/80 %/95 %/' app.log > nuevo.log
$ diff app.log nuevo.log
3c3
< 10:02 aviso: disco al 80 %
---
> 10:02 aviso: disco al 95 %
$ diff -u app.log app.log && echo iguales
iguales
```

`<` es la línea del primero y `>`, la del segundo. Con `-u` se obtiene el formato de Git.

Sigue con [Tuberías y redirecciones](../texto/tuberias.md).
