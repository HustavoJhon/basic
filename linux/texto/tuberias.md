# Tuberías y redirecciones

Cada programa tiene tres canales:

| Número | Nombre | Va a |
|---|---|---|
| 0 | Entrada (`stdin`) | El teclado |
| 1 | Salida (`stdout`) | La pantalla |
| 2 | Errores (`stderr`) | La pantalla, por separado |

Redirigir es cambiar ese destino.

## A un archivo

```console
$ echo uno > lista.txt
$ echo dos >> lista.txt
$ cat lista.txt
uno
dos
$ echo tres > lista.txt
$ cat lista.txt
tres
```

`>` **vacía** el archivo antes de escribir; `>>` añade.

Por eso `sort lista.txt > lista.txt` lo deja vacío: la shell lo vacía antes de que `sort` lo lea.
Usa `sort -o lista.txt lista.txt`.

## Los errores van aparte

```console
$ ls lista.txt nada.txt > bien.txt 2> mal.txt
$ cat bien.txt
lista.txt
$ cat mal.txt
ls: cannot access 'nada.txt': No such file or directory
```

| Se escribe | Efecto |
|---|---|
| `2> f` | Guarda solo los errores |
| `> f 2>&1` | Guarda las dos cosas en `f` |
| `&> f` | Lo mismo, en Bash |
| `2>/dev/null` | Descarta los errores |

El orden importa: `2>&1 > f` manda los errores a la pantalla, porque `2>&1` copia el destino que
tiene `1` en ese momento.

## Tuberías

`a | b` conecta la salida de `a` con la entrada de `b`. Se ejecutan a la vez y no crean archivos
intermedios.

```console
$ printf 'pera\nmanzana\npera\nkiwi\n' > fruta.txt
$ sort fruta.txt | uniq -c
      1 kiwi
      1 manzana
      2 pera
$ sort fruta.txt | uniq -c | sort -rn | head -n 1
      2 pera
```

Construye las tuberías **paso a paso**, mirando la salida cada vez que añades un comando.

`tee` guarda y deja pasar:

```console
$ sort fruta.txt | tee ordenada.txt | wc -l
4
$ head -n 2 ordenada.txt
kiwi
manzana
```

## Dar la entrada

```console
$ wc -l < fruta.txt
4
$ cat <<FIN
> Hola, $USER
> Son dos líneas
> FIN
Hola, ana
Son dos líneas
$ grep -c a <<< "casa"
1
```

`<<FIN` se llama *here-document*. Con `<<'FIN'`, entre comillas, no se sustituyen las variables.
`<<<` pasa un solo texto.

## Encadenar según el resultado

| Se escribe | Ejecuta `b`… |
|---|---|
| `a ; b` | Siempre |
| `a && b` | Si `a` ha ido bien |
| `a \|\| b` | Si `a` ha fallado |

```console
$ mkdir copia && echo creado
creado
$ mkdir copia 2>/dev/null || echo "ya existía"
ya existía
```

## `sudo` y las redirecciones

`sudo echo x > /etc/archivo` falla: quien abre el archivo es tu shell, sin permisos. Se hace así:

```bash
echo x | sudo tee -a /etc/archivo > /dev/null
```

Sigue con [Buscar con `grep`](grep.md).
