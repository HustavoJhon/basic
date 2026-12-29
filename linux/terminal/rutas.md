# Rutas y directorios

Todo cuelga de un único directorio, la raíz `/`. No hay unidades como `C:`.

```console
$ pwd
/home/ana
$ cd proyectos/web
$ pwd
/home/ana/proyectos/web
$ ls
css
index.html
```

En tu pantalla `ls` repartirá los nombres en columnas; aquí van uno por línea.

## Absolutas y relativas

- **Absoluta**: empieza por `/` y vale desde cualquier sitio: `/home/ana/proyectos`.
- **Relativa**: parte de donde estás: `css`, `../api`.

| Símbolo | Es |
|---|---|
| `.` | El directorio actual |
| `..` | El de arriba |
| `~` | Tu directorio personal |
| `-` | En `cd -`, el anterior |

```console
$ cd ../api
$ pwd
/home/ana/proyectos/api
$ cd ~
$ pwd
/home/ana
$ cd -
/home/ana/proyectos/api
```

`cd` sin nada también lleva a tu directorio personal.

## Ver qué hay

```console
$ cd ~/proyectos
$ ls -F
api/
web/
$ touch .oculto
$ ls -a
.
..
.oculto
api
web
```

Los nombres que empiezan por punto están ocultos: es solo una costumbre para archivos de
configuración, no una protección.

| Opción de `ls` | Efecto |
|---|---|
| `-l` | Detalles: permisos, dueño, tamaño y fecha |
| `-h` | Tamaños legibles, junto con `-l` |
| `-t` | Primero lo más reciente |
| `-R` | También los subdirectorios |

## Partes de una ruta

```console
$ dirname /home/ana/foto.jpg
/home/ana
$ basename /home/ana/foto.jpg
foto.jpg
$ realpath web/../api
/home/ana/proyectos/api
```

## Dónde está cada cosa

| Quiero… | Está en |
|---|---|
| Mis archivos | `/home/usuario` |
| La configuración del sistema | `/etc` |
| La configuración de mis programas | `~/.config` y `~/.algo` |
| Los registros | `/var/log` |
| Los programas instalados | `/usr/bin` |
| Algo que se borre solo | `/tmp` |

## Cuidado con

- **Mayúsculas**: `Fotos` y `fotos` son distintos.
- **Espacios**: `cd Mis fotos` son dos argumentos. Usa comillas, `cd "Mis fotos"`, o mejor evita
  los espacios.
- `/etc` no es `etc`: la barra inicial lo cambia todo.

Sigue con [Crear, copiar, mover y borrar](archivos.md).
