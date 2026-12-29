# Instalar y actualizar programas

Un **gestor de paquetes** descarga programas de repositorios de confianza, instala lo que
necesitan y los actualiza todos juntos.

| Tarea | Debian, Ubuntu | Fedora | Arch |
|---|---|---|---|
| Actualizar todo | `sudo apt update && sudo apt upgrade` | `sudo dnf upgrade` | `sudo pacman -Syu` |
| Buscar | `apt search x` | `dnf search x` | `pacman -Ss x` |
| Instalar | `sudo apt install x` | `sudo dnf install x` | `sudo pacman -S x` |
| Quitar | `sudo apt remove x` | `sudo dnf remove x` | `sudo pacman -Rs x` |
| Información | `apt show x` | `dnf info x` | `pacman -Si x` |
| ¿Qué paquete trajo este archivo? | `dpkg -S ruta` | `rpm -qf ruta` | `pacman -Qo ruta` |
| Archivos de un paquete | `dpkg -L x` | `rpm -ql x` | `pacman -Ql x` |

`apt update` solo actualiza la **lista**; `apt upgrade` instala las versiones nuevas.

En Arch no uses `pacman -Sy paquete`: actualiza la lista sin el resto del sistema y puede dejar
programas incompatibles. Siempre `-Syu`.

## Otras formas

| Formato | Ventaja | Coste |
|---|---|---|
| Flatpak, Snap | Funcionan igual en todas las distribuciones y van aislados | Ocupan más |
| AppImage | Un solo archivo, sin instalar | Se actualiza a mano, si no lo hace el programa |
| AUR (Arch) | Hay casi de todo | Lo publican usuarios: lee el `PKGBUILD` antes |
| Compilar | La versión que quieras | Lo mantienes tú |

Los programas que instales a mano van en `/usr/local` o `~/.local/bin`, nunca en `/usr/bin`: ese
lo controla el gestor.

Las herramientas de un lenguaje se instalan por proyecto, por ejemplo con un entorno virtual de
Python. No uses `sudo pip install`: puede romper programas del sistema.

## ¿Es de fiar?

Los paquetes van **firmados**, y el gestor comprueba la firma. `curl … | sudo bash` se salta esa
comprobación: descarga el script, léelo y ejecútalo después.

## Si algo se rompe

```bash
sudo apt --fix-broken install        # Debian: dependencias a medias
pacman -Qkk paquete                  # Arch: archivos modificados
sudo dnf history undo last           # Fedora: deshacer la última operación
less /var/log/pacman.log             # qué se cambió y cuándo
```

Sigue con [Servicios con systemd](servicios.md).
