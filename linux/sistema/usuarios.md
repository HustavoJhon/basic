# Usuarios, grupos y `sudo`

Cada archivo y cada proceso pertenecen a un usuario. Así un programa tuyo no puede tocar lo de los
demás.

```console
$ id
uid=1000(ana) gid=1000(ana) groups=1000(ana),998(wheel),1002(devs)
$ groups
ana wheel devs
```

```console
$ grep ana /etc/passwd
ana:x:1000:1000:Ana:/home/ana:/bin/bash
```

Cada línea de `/etc/passwd` tiene siete campos separados por `:`: nombre, contraseña (`x`: está
cifrada en `/etc/shadow`), número de usuario, número de grupo, descripción, directorio personal y
shell.

| Usuario | Número | Es |
|---|---|---|
| `root` | 0 | El administrador: puede hacerlo todo |
| Del sistema | 1–999 | Para servicios. No inician sesión |
| Personas | Desde 1000 | Tú |

Un servicio con su propio usuario hace menos daño si alguien lo ataca.

## `sudo`

Ejecuta **un** comando como administrador, con tu contraseña:

```bash
sudo pacman -Syu
sudo -u postgres psql     # como otro usuario
sudoedit /etc/hosts       # editar un archivo del sistema
sudo -l                   # qué puedes hacer
```

Es mejor que entrar como `root`: queda registrado y solo afecta a ese comando.

Si algo da `Permission denied`, piensa antes de repetirlo con `sudo`. Un comando copiado de
Internet y ejecutado con `sudo` puede cambiar cualquier cosa.

## Gestionar usuarios

```bash
sudo useradd -m -s /bin/bash eva    # -m crea su directorio
sudo passwd eva
sudo usermod -aG devs eva           # añadirla a un grupo
sudo userdel -r eva                 # borrarla con sus archivos
```

En `usermod`, `-G` **sin** `-a` reemplaza todos sus grupos. Así es fácil quedarse sin `sudo`.

Los grupos nuevos se aplican al volver a iniciar sesión.

El permiso para usar `sudo` se da con un grupo: `wheel` en Arch y Fedora, `sudo` en Debian y
Ubuntu. Se configura con `visudo`, que comprueba la sintaxis antes de guardar.

## Cuentas de servicio

```bash
sudo useradd -r -s /usr/bin/nologin miapp
```

`-r` crea una cuenta del sistema y `nologin` impide iniciar sesión con ella.

Sigue con [Permisos de archivos](permisos.md).
