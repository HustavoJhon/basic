# Comprimir y hacer copias

## `tar`: muchos archivos en uno

```console
$ tar -czf web.tar.gz web
$ tar -tf web.tar.gz
web/
web/index.html
web/css/
web/css/a.css
$ mkdir restaurado
$ tar -xf web.tar.gz -C restaurado
$ ls restaurado/web
css
index.html
```

| Letra | Significa |
|---|---|
| `c`, `x`, `t` | Crear, extraer, listar |
| `f` | El nombre del archivo va a continuación |
| `z` / `J` / `--zstd` | gzip / xz / zstd |
| `v` | Muestra cada archivo |
| `-C dir` | Trabaja en ese directorio |

Al extraer, `tar` reconoce la compresión solo. **Lista** antes de extraer algo ajeno: puede que no
lleve un directorio propio y lo mezcle todo.

`gzip` está en todas partes, `zstd` es muy rápido y `xz` comprime más pero es lento. Para
compartir con Windows, `zip -r web.zip web`.

## `rsync`: copiar solo lo que cambia

```console
$ mkdir copia
$ rsync -a web/ copia/
$ echo 'p{}' > web/css/b.css
$ rm web/index.html
$ rsync -a --delete --itemize-changes --omit-dir-times web/ copia/
*deleting   index.html
>f+++++++++ css/b.css
$ ls -R copia
copia:
css

copia/css:
a.css
b.css
```

La **barra final** del origen importa: `web/` copia su contenido; `web`, el directorio.

| Opción | Efecto |
|---|---|
| `-a` | Conserva permisos, fechas y enlaces |
| `-n`, `--dry-run` | Simula. Úsala siempre antes de `--delete` |
| `--delete` | Borra en el destino lo que ya no está en el origen |
| `--exclude 'x'` | Omite |
| `-z` | Comprime al enviar por red |
| `--info=progress2` | Muestra el avance |

Por red se escribe igual: `rsync -az web/ ana@servidor:/srv/web/`.

## Una copia de verdad

- Regla **3-2-1**: tres copias, en dos soportes, una fuera de casa.
- `rsync --delete` a un disco **no basta**: un borrado por error se copia también. Hacen falta
  versiones.
- Programas como `restic` y `borg` guardan versiones, cifran y no repiten datos:

```bash
restic -r /mnt/copia init
restic -r /mnt/copia backup ~/documentos
restic -r /mnt/copia snapshots
restic -r /mnt/copia restore latest --target /tmp/prueba
restic -r /mnt/copia forget --keep-daily 7 --keep-weekly 4 --prune
```

Si pierdes la contraseña de una copia cifrada, pierdes la copia.

- Las bases de datos se copian con su herramienta (`pg_dump`), no copiando sus archivos en uso.
- **Restaura de vez en cuando.** Sin probarla, no sabes si tienes una copia.

## Comprobar que es igual

```console
$ (cd web && find . -type f -exec sha256sum {} +) > sumas.txt
$ (cd copia && sha256sum -c ../sumas.txt)
./css/b.css: OK
./css/a.css: OK
```

Sigue con [El sistema va lento: ¿por qué?](recursos.md).
