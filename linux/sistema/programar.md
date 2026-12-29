# Programar tareas

Hay dos formas de ejecutar algo a una hora: **cron**, clásica y breve, y los **temporizadores** de
systemd.

## cron

`crontab -e` edita tus tareas y `crontab -l` las muestra. Cada línea tiene cinco campos y un
comando:

```text
┌ minuto (0-59)
│ ┌ hora (0-23)
│ │ ┌ día del mes (1-31)
│ │ │ ┌ mes (1-12)
│ │ │ │ ┌ día de la semana (0-7; 0 y 7 son domingo)
│ │ │ │ │
0 3 * * * /home/ana/bin/copia.sh
```

| Línea | Cuándo |
|---|---|
| `*/15 * * * *` | Cada 15 minutos |
| `0 9 * * 1-5` | A las 9:00, de lunes a viernes |
| `30 2 1 * *` | El día 1 de cada mes, a las 2:30 |
| `@daily`, `@reboot` | Una vez al día, al arrancar |

Si indicas día del mes **y** día de la semana, se ejecuta cuando se cumple **cualquiera** de los
dos.

Errores típicos:

- El `PATH` de cron es mínimo: usa rutas completas.
- `%` tiene un significado especial: escribe `\%`, por ejemplo `date +\%F`.
- Nadie ve la salida: guárdala con `>> /home/ana/copia.log 2>&1`.
- Si el equipo está apagado a esa hora, la tarea se pierde.

## Temporizadores

Son dos archivos con el mismo nombre. `copia.service` dice **qué**:

```ini
[Unit]
Description=Copia de seguridad

[Service]
Type=oneshot
ExecStart=/home/ana/bin/copia.sh
```

Y `copia.timer`, **cuándo**:

```ini
[Unit]
Description=Copia de seguridad diaria

[Timer]
OnCalendar=*-*-* 03:00
Persistent=true

[Install]
WantedBy=timers.target
```

Se activa el `.timer`, no el `.service`:

```bash
systemctl --user enable --now copia.timer
systemctl --user list-timers
systemctl --user start copia.service    # probarlo ahora
journalctl --user -u copia
```

`Persistent=true` ejecuta al encender lo que se perdió con el equipo apagado. Para comprobar una
fecha:

```console
$ systemd-analyze calendar --base-time='2024-05-17 12:00' 'Mon..Fri 09:00' | grep -E 'Normalized|Next'
Normalized form: Mon..Fri *-*-* 09:00:00
    Next elapse: Mon 2024-05-20 09:00:00 UTC
```

## ¿Cuál uso?

| Necesito | Mejor |
|---|---|
| Algo rápido, o un sistema sin systemd | cron |
| Registro, reintentos o recuperar ejecuciones perdidas | Temporizador |
| Una sola vez, más tarde | `at` o `systemd-run --on-active=10m comando` |

## Que no se solape

Si una tarea dura más que su intervalo, habría dos a la vez. `flock` lo evita:

```console
$ flock -n /tmp/copia.lock sleep 1 &
$ sleep 0.3; flock -n /tmp/copia.lock echo copiando || echo "ya se está ejecutando"
ya se está ejecutando
```

Un temporizador de systemd no tiene ese problema: no inicia un servicio que ya está activo.

Sigue con [Discos, particiones y montaje](discos.md).
