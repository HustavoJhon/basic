# Servicios con systemd

Un **servicio** es un programa que funciona de fondo, como una base de datos. systemd los inicia,
los vigila y guarda lo que escriben.

```bash
systemctl status nginx
sudo systemctl start nginx      # ahora
sudo systemctl enable nginx     # en cada arranque
sudo systemctl enable --now nginx   # las dos cosas
```

**Iniciar** y **activar** son independientes: un servicio iniciado pero no activado no estará al
reiniciar.

| Orden | Hace |
|---|---|
| `stop` / `disable` | Detener / no iniciar al arrancar |
| `restart` | Parar e iniciar |
| `reload` | Releer la configuración sin parar, si lo admite |
| `mask` | Impedir que se inicie de ninguna forma |
| `is-active`, `is-enabled` | Responder para un script |
| `list-units --failed` | Ver los que han fallado |

## Crear uno propio

Se escribe un archivo de unidad en `/etc/systemd/system/miapp.service`:

```ini
[Unit]
Description=Mi aplicación
Wants=network-online.target
After=network-online.target

[Service]
ExecStart=/usr/local/bin/miapp --puerto 8080
User=miapp
Restart=on-failure
RestartSec=5
EnvironmentFile=/etc/miapp.env

[Install]
WantedBy=multi-user.target
```

- `ExecStart` necesita la ruta completa y no es una shell: no hay tuberías ni `&&`.
- `After` solo ordena; para que además arranque la otra unidad hace falta `Wants` o `Requires`.
- `User` evita ejecutarlo como `root`.
- `Restart=on-failure` lo levanta si se cae.

Después de crear o cambiar una unidad:

```bash
systemd-analyze verify /etc/systemd/system/miapp.service
sudo systemctl daemon-reload
sudo systemctl enable --now miapp
```

Para cambiar un servicio del sistema, usa `sudo systemctl edit nginx`: guarda solo tus cambios
aparte y las actualizaciones no los pisan.

## Servicios de tu usuario

Con `--user` no hace falta `sudo`. Van en `~/.config/systemd/user/` y su `[Install]` usa
`WantedBy=default.target`:

```bash
systemctl --user enable --now sincroniza
loginctl enable-linger ana     # que funcionen sin sesión abierta
```

## Cuando no arranca

1. `systemctl status miapp`: el estado y las últimas líneas.
2. `journalctl -u miapp -b`: todo lo que ha escrito desde el arranque.
3. Ejecuta la línea de `ExecStart` a mano, como ese usuario: `sudo -u miapp …`.

Sigue con [Registros: saber qué ha pasado](registros.md).
