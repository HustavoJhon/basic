# Cómo arranca Linux

Conocer el orden ayuda a saber **dónde** se ha parado.

1. **Firmware** (UEFI): comprueba el equipo y busca un cargador en la partición EFI.
2. **Gestor de arranque** (GRUB, systemd-boot, Limine): permite elegir sistema y carga el kernel.
3. **Kernel**: detecta el hardware. Usa un pequeño sistema temporal, el *initramfs*, con lo
   necesario para montar el disco.
4. **systemd**, el proceso 1: monta los discos e inicia los servicios.
5. **Inicio de sesión**, en texto o gráfico.

## Hasta dónde llega: los *targets*

| Target | Es |
|---|---|
| `rescue.target` | Mínimo, para reparar |
| `multi-user.target` | Todo, sin gráficos: un servidor |
| `graphical.target` | Con escritorio |

```bash
systemctl get-default
sudo systemctl set-default multi-user.target
```

## ¿Por qué tarda?

```bash
systemd-analyze                 # tiempo de cada fase
systemd-analyze blame           # servicios más lentos
systemd-analyze critical-chain  # los que de verdad han retrasado el final
```

`blame` engaña: un servicio lento que se inicia en paralelo quizá no retrase nada. Fíjate en
`critical-chain`.

## El kernel

```bash
uname -r                 # versión en uso
cat /proc/cmdline        # opciones con las que arrancó
lsmod                    # módulos cargados, como los controladores
sudo dmesg --level=err,warn
```

Los ajustes del kernel se leen y cambian con `sysctl`. Para que duren, van en un archivo de
`/etc/sysctl.d/`:

```console
$ sysctl kernel.ostype
kernel.ostype = Linux
$ cat /proc/sys/kernel/ostype
Linux
```

Tras actualizar el kernel hay que **reiniciar** para usarlo.

## Si no arranca

| Se queda en… | Prueba |
|---|---|
| El firmware no ve el disco | Revisar el orden de arranque en la UEFI |
| `grub rescue>` | Reinstalar el gestor desde un USB |
| `Kernel panic` | Elegir un kernel anterior en el menú |
| `emergency mode` | Suele ser `/etc/fstab`: `journalctl -xb` |
| Pantalla negra tras el arranque | `Ctrl+Alt+F3` da una terminal de texto |

En el menú de GRUB, la tecla `e` edita las opciones solo para ese arranque. Añadir
`systemd.unit=rescue.target` al final de la línea `linux` inicia en modo de reparación.

## Reparar desde un USB

Se arranca con el USB de instalación, se montan las particiones y se «entra» en el sistema
instalado con `chroot`:

```bash
sudo mount /dev/nvme0n1p2 /mnt
sudo mount /dev/nvme0n1p1 /mnt/boot
sudo arch-chroot /mnt       # en Arch
```

En otras distribuciones hay que montar antes `/dev`, `/proc` y `/sys` dentro de `/mnt` y usar
`chroot /mnt`. Dentro ya puedes corregir archivos, reinstalar el kernel o el gestor de arranque.

Ten siempre a mano un USB de arranque.

Sigue con [Comprimir y hacer copias](copias.md).
