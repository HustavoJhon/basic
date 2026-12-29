# SSH: trabajar en otro equipo

```bash
ssh ana@servidor
ssh -p 2222 ana@servidor
ssh ana@servidor 'df -h'       # un comando y volver
```

La primera vez muestra la **huella** del servidor. Compárala con la que te dé quien lo administra.
Si más adelante avisa de que ha cambiado, no sigas hasta saber por qué: puede ser una
reinstalación o alguien en medio.

## Claves en vez de contraseñas

```bash
ssh-keygen -t ed25519 -C "portátil"
ssh-copy-id ana@servidor
```

Se crean dos archivos:

| Archivo | Qué hacer con él |
|---|---|
| `~/.ssh/id_ed25519` | La clave **privada**. No sale nunca de tu equipo. Ponle contraseña |
| `~/.ssh/id_ed25519.pub` | La pública. Se copia a los servidores |

En el servidor, las claves admitidas están en `~/.ssh/authorized_keys`, una por línea. `ssh-add`
recuerda la contraseña de tu clave durante la sesión.

SSH ignora los archivos con permisos demasiado abiertos: el directorio `~/.ssh` va en 700 y las
claves, en 600.

## `~/.ssh/config`

```text
Host web
    HostName 203.0.113.10
    User ana
    Port 2222

Host interno
    HostName 10.0.0.5
    User ana
    ProxyJump web
```

Ahora basta con `ssh web`. `ProxyJump` entra en un equipo interno pasando por otro. Sirve también
para `scp`, `rsync` y `git`.

Para ver qué se aplicará sin conectar:

```console
$ ssh -T -F config -G web | grep -E '^(user|hostname|port) '
user ana
hostname 203.0.113.10
port 2222
```

## Copiar archivos

```bash
scp informe.pdf web:/srv/docs/
rsync -az --info=progress2 fotos/ web:/srv/fotos/
```

## Túneles

```bash
ssh -N -L 5433:localhost:5432 web
```

La base de datos del servidor, que solo escucha en su `localhost`, queda accesible en el puerto
5433 de tu equipo. Así no hay que abrirla a Internet.

## Que no se corte el trabajo

En el servidor, abre `tmux`. Con `Ctrl+B` y `d` sales sin detener nada, y `tmux attach` te
devuelve a donde estabas, también si se cae la conexión.

## No funciona

`ssh -v web` muestra cada paso. Con `Permission denied (publickey)`, revisa el usuario, que se
ofrezca la clave correcta y los permisos de `~/.ssh` en el servidor.

Proteger el servidor se explica en [Hardening](../security/hardening.md).

Sigue con [Hardening básico](../security/hardening.md).
