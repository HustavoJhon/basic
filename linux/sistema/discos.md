# Discos, particiones y montaje

Un disco se divide en **particiones**; cada una se formatea con un **sistema de archivos** y se
**monta** en un directorio.

```console
$ lsblk -f
NAME        FSTYPE FSVER LABEL UUID                                 MOUNTPOINTS
nvme0n1
├─nvme0n1p1 vfat   FAT32       5E1A-93F2                            /boot
└─nvme0n1p2 ext4   1.0         6f1c0b9e-2d6a-4c55-9b0e-0d3f6a4f1b2c /
sda
└─sda1      ext4   1.0   datos 2b7c4d10-8f3e-4b1a-a1d7-55c2e9d0f7a3
```

Aquí `sda1` está formateada pero sin montar. Los discos SATA y USB se llaman `sda`, `sdb`…; los
NVMe, `nvme0n1`.

## ¿Cuánto espacio queda?

```bash
df -h                                  # por sistema de archivos
du -sh ~/* | sort -h                   # qué ocupa en mi directorio
du -xh --max-depth=1 / 2>/dev/null | sort -h
```

```console
$ du -ch --apparent-size datos/*/* | sort -h
200K	datos/textos/b.txt
3.0M	datos/fotos/a.raw
3.2M	total
```

Si `df` dice que está lleno y `du` no encuentra el motivo:

- Un proceso mantiene abierto un archivo ya borrado: `sudo lsof +L1`. El espacio vuelve al
  reiniciarlo.
- Se han agotado los **inodos**, uno por archivo: `df -i`.

## Montar

```bash
sudo mkdir -p /mnt/datos
sudo mount /dev/sda1 /mnt/datos
findmnt /mnt/datos
sudo umount /mnt/datos
```

Si `umount` responde `target is busy`, algo lo está usando: míralo con `lsof +f -- /mnt/datos`, y
comprueba que tu terminal no esté dentro.

No desconectes un USB sin desmontarlo: los datos pueden seguir en memoria.

## Al arrancar: `/etc/fstab`

```text
# dispositivo                               montaje     tipo  opciones          dump  orden
UUID=2b7c4d10-8f3e-4b1a-a1d7-55c2e9d0f7a3   /mnt/datos  ext4  defaults,nofail   0     2
```

Usa el UUID: `sda` puede ser otro disco mañana. `nofail` deja arrancar aunque falte el disco.

Un error aquí puede impedir que el equipo arranque. Compruébalo **antes de reiniciar**:

```bash
sudo findmnt --verify
sudo systemctl daemon-reload && sudo mount -a
```

## Preparar un disco nuevo

Esto **borra** su contenido. Mira dos veces el nombre con `lsblk`:

```bash
sudo parted /dev/sdX mklabel gpt mkpart datos ext4 1MiB 100%
sudo mkfs.ext4 -L datos /dev/sdX1
```

| Sistema | Destaca por |
|---|---|
| ext4 | Fiable y sencillo. La opción por defecto en muchas distribuciones |
| Btrfs | Instantáneas y compresión |
| XFS | Archivos y discos grandes |
| exFAT | Compartir con Windows y macOS |

## Practicar sin riesgo

Un archivo puede hacer de disco:

```console
$ truncate -s 64M disco.img
$ mkfs.ext4 -q disco.img
$ file disco.img | cut -d, -f1
disco.img: Linux rev 1.0 ext4 filesystem data
```

Sigue con [Cómo arranca Linux](arranque.md).
