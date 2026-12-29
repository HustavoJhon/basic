# La terminal y la ayuda

La **terminal** es la ventana; la **shell** es el programa que lee lo que escribes y lo ejecuta.
La más común es Bash.

## Cómo es un comando

```console
$ echo hola
hola
$ ls -l --human-readable notas.txt
-rw-r--r-- 1 ana ana 5 May 17  2024 notas.txt
```

`ls` es el programa, `-l` y `--human-readable` son **opciones** (corta y larga) y `notas.txt` es
el **argumento**. Todo se separa con espacios. Las opciones cortas se pueden juntar: `ls -la` es
`ls -l -a`.

En estos documentos, `$` indica dónde escribes tú. No se teclea. Si vieras `#`, serías el
administrador, `root`.

## Quién soy y dónde estoy

```console
$ whoami
ana
$ hostname
equipo
$ pwd
/home/ana
```

## Pedir ayuda

| Comando | Qué da |
|---|---|
| `man ls` | El manual completo. Se busca con `/texto` y se sale con `q` |
| `ls --help` | Un resumen |
| `help cd` | Ayuda de las órdenes propias de Bash |
| `type cd` | Si es un programa, un alias o parte de la shell |
| `apropos copia` | Manuales que hablan de un tema |

```console
$ type cd
cd is a shell builtin
$ type mkdir
mkdir is /usr/bin/mkdir
```

En la sintaxis de un manual, `[algo]` es opcional, `algo...` se puede repetir y `a|b` significa
«uno u otro».

## Escribir menos

| Tecla | Efecto |
|---|---|
| `Tab` | Completa nombres. Dos veces, muestra las opciones |
| `↑` `↓` | Comandos anteriores |
| `Ctrl+R` | Busca en el historial |
| `Ctrl+C` | Detiene lo que se está ejecutando |
| `Ctrl+D` | Fin de la entrada, o cierra la shell |
| `Ctrl+A` / `Ctrl+E` | Principio / final de la línea |
| `Ctrl+L` | Limpia la pantalla |

`Tab` no solo ahorra tiempo: si no completa, es que el nombre está mal escrito.

## Entender un error

```console
$ lss
bash: lss: command not found
$ ls no-existe
ls: cannot access 'no-existe': No such file or directory
```

El primero no encuentra el **programa**; el segundo, el **archivo**. Lee siempre el final de la
línea: dice la causa.

Un comando que termina bien no suele decir nada. Su resultado queda en `$?`: 0 es que ha ido bien.

```console
$ ls no-existe
ls: cannot access 'no-existe': No such file or directory
$ echo $?
2
```

## Practica

1. Abre `man ls`, busca `size` y encuentra la opción que ordena por tamaño.
2. Escribe `ls /et`, pulsa `Tab` y mira qué ocurre.

Sigue con [Rutas y directorios](rutas.md).
