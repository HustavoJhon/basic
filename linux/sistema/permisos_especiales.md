# Permisos especiales

## `umask`: los permisos al crear

```console
$ umask
0022
$ touch normal; mkdir dir
$ stat -c '%a %n' normal dir
644 normal
755 dir
$ umask 077
$ touch privado; stat -c '%a %n' privado
600 privado
$ umask 022
```

Un archivo nace con 666 y un directorio con 777, y `umask` indica qué se quita. Con 077 solo tú
tienes acceso: útil antes de crear un archivo con secretos.

## Los tres bits especiales

| Bit | Número | En un archivo | En un directorio |
|---|---|---|---|
| *setuid* | 4 | Se ejecuta como su **dueño** | — |
| *setgid* | 2 | Se ejecuta con su grupo | Lo que se cree dentro hereda el grupo |
| *sticky* | 1 | — | Solo el dueño de cada archivo puede borrarlo |

```console
$ ls -ld /tmp /usr/bin/passwd | cut -c1-10
drwxrwxrwt
-rwsr-xr-x
```

- La `t` de `/tmp` permite que todos escriban sin borrarse los archivos unos a otros.
- La `s` de `passwd` es necesaria: cambia tu contraseña en un archivo que solo puede modificar
  `root`.

Un programa *setuid* de `root` con un fallo da control total. Para revisar cuáles hay:

```bash
find / -perm -4000 -type f 2>/dev/null
```

## Un directorio compartido

```console
$ mkdir equipo
$ chmod 2770 equipo
$ stat -c '%a %A' equipo
2770 drwxrws---
```

Con `sudo chgrp devs equipo`, todos los del grupo `devs` trabajan en él y los archivos nuevos son
del grupo.

## ACL: permisos para una persona más

Los permisos normales solo distinguen dueño, grupo y otros. Una ACL añade excepciones:

```console
$ setfacl -m u:leo:rw informe.txt
$ getfacl informe.txt
# file: informe.txt
# owner: ana
# group: ana
user::rw-
user:leo:rw-
group::r--
mask::rw-
other::r--

$ ls -l informe.txt | cut -c1-11
-rw-rw-r--+
```

El `+` del final avisa de que hay una ACL. Se quita con `setfacl -b informe.txt`.

## *Capabilities*

Dividen el poder de `root` en permisos sueltos. Por ejemplo, abrir un puerto por debajo de 1024
sin ser administrador:

```bash
sudo setcap cap_net_bind_service=+ep ./servidor
getcap ./servidor
```

## Inmutable

`sudo chattr +i archivo` impide que nadie lo modifique, ni siquiera `root`, hasta hacer
`chattr -i`. Si un archivo no se deja borrar, mira `lsattr`.

Sigue con [Procesos y señales](procesos.md).
