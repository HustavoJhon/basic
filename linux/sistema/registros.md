# Registros: saber qué ha pasado

Casi todos los problemas dejan un mensaje. Hay dos sitios donde mirar: el diario de systemd y los
archivos de `/var/log`.

## `journalctl`

```bash
journalctl -u nginx              # de un servicio
journalctl -u nginx -f           # en vivo
journalctl -b                    # desde este arranque
journalctl -b -1                 # del arranque anterior
journalctl -p err -b             # solo errores
journalctl --since "10 min ago"
journalctl --since 09:00 --until 09:30
journalctl -k                    # mensajes del kernel
journalctl _PID=1234
```

Los filtros se combinan: `journalctl -u nginx -p warning --since today`.

| Nivel | Nombre |
|---|---|
| 0–2 | `emerg`, `alert`, `crit` |
| 3 | `err` |
| 4 | `warning` |
| 5–6 | `notice`, `info` |
| 7 | `debug` |

`-p err` incluye ese nivel y los más graves. Con `-o json` la salida se puede procesar con `jq`.

Para ver los mensajes de todo el sistema hace falta `sudo` o estar en un grupo como
`systemd-journal`.

## Archivos

| Archivo | Contiene |
|---|---|
| `/var/log/syslog` o `messages` | General, en algunas distribuciones |
| `/var/log/auth.log` o `secure` | Inicios de sesión y `sudo` |
| `/var/log/nginx/` | Un directorio por programa |

Aquí se aplica todo lo aprendido sobre texto. ¿Quién ha fallado más veces la contraseña?

```console
$ grep 'Failed password' auth.log | awk '{ print $(NF-2) }' | sort | uniq -c | sort -rn
      3 203.0.113.7
      1 10.0.0.9
```

¿Y qué pasó a las 10:01?

```console
$ grep 'T10:01' auth.log | cut -d' ' -f3-
sshd[230]: Failed password for root from 203.0.113.7 port 41022
sshd[230]: Failed password for root from 203.0.113.7 port 41022
```

## Que no llenen el disco

```bash
journalctl --disk-usage
sudo journalctl --vacuum-time=2weeks
```

El tamaño máximo se fija con `SystemMaxUse=` en `/etc/systemd/journald.conf`. Los archivos sueltos
los renueva `logrotate`: comprime los antiguos como `app.log.1.gz`, que se leen con `zless` o
`zgrep`.

## Escribir en el diario

```bash
logger -t copia "terminada en 42 s"
journalctl -t copia
```

Dentro de un servicio basta con `echo`: systemd recoge su salida.

## Método

1. ¿A qué hora ocurrió? Acota con `--since`.
2. Busca el **primer** error, no el último.
3. ¿Qué cambió justo antes? Una actualización, un reinicio, una configuración.

Sigue con [Programar tareas](programar.md).
