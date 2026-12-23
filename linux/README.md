# Linux

Apuntes y referencias para administración y uso diario de Linux.

## Secciones

- [command/](command/README.md): comandos y tareas comunes (incluye notas de dual boot).
- [Permisos, procesos y servicios](command/permisos_y_procesos.md): `chmod`, `kill`, `systemctl` y tuberías.
- [Red](command/LAN%20Wi-Fi%20SAMBA%20IP/readme.md): interfaces, rutas y [cortafuegos](command/LAN%20Wi-Fi%20SAMBA%20IP/ip.md).
- [security/](security/): prácticas básicas de seguridad.
- [vim/](vim/): atajos y uso del editor.

## Las piezas de un sistema Linux

1. **Kernel:** habla con el hardware y reparte memoria y procesador.
2. **Shell:** interpreta los comandos que escribes, como Bash o Zsh.
3. **Utilidades:** programas básicos como `ls`, `cp` o `grep`.
4. **Gestor de paquetes:** instala y actualiza programas.
5. **Escritorio:** opcional, la parte gráfica.

Una **distribución** es una combinación concreta de esas piezas.

| Familia | Ejemplos | Instalar un programa |
|---|---|---|
| Debian | Debian, Ubuntu, Mint | `sudo apt install vim` |
| Red Hat | Fedora, RHEL, Rocky | `sudo dnf install vim` |
| Arch | Arch, Manjaro, Omarchy | `sudo pacman -Syu vim` |

## Los directorios principales

| Ruta | Contenido |
|---|---|
| `/home` | Archivos de cada usuario |
| `/etc` | Configuración del sistema |
| `/var` | Datos que cambian, como los logs en `/var/log` |
| `/usr` | Programas y librerías instalados |
| `/tmp` | Archivos temporales |
| `/dev` | Dispositivos, como `/dev/sda` |
| `/proc` | Información viva del kernel y los procesos |
