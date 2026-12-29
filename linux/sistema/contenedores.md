# Qué es un contenedor por dentro

Un contenedor **no** es una máquina virtual: es un proceso normal de tu sistema al que el kernel
le enseña un mundo reducido. Se construye con tres piezas.

## 1. *Namespaces*: qué ve

| Tipo | Aísla |
|---|---|
| `pid` | Los procesos |
| `net` | Interfaces, puertos y rutas |
| `mnt` | Los sistemas de archivos montados |
| `uts` | El nombre del equipo |
| `user` | Los números de usuario |
| `ipc`, `cgroup`, `time` | Comunicación, límites y relojes |

`unshare` crea un proceso con los suyos propios. No hace falta Docker ni ser administrador:

```console
$ unshare --user --map-root-user --uts bash -c 'hostname caja; hostname; id -u'
caja
0
$ hostname; id -u
equipo
1000
```

Algunas distribuciones, como Ubuntu, limitan esta función y responden `Operation not permitted`.

Dentro parece `root` y ha cambiado el nombre del equipo; fuera, nada ha cambiado. Con los procesos
ocurre lo mismo:

```console
$ unshare --user --map-root-user --pid --fork --mount-proc ps -o pid,comm
    PID COMMAND
      1 ps
```

Los *namespaces* de cada proceso están en `/proc/PID/ns`, y `lsns` los muestra.

## 2. *cgroups*: cuánto puede usar

Limitan memoria, CPU y número de procesos de un grupo. systemd los usa para cada servicio:

```bash
systemd-cgls                       # el árbol de grupos
systemd-cgtop                      # consumo por grupo
systemd-run --user --scope -p MemoryMax=200M ./programa
```

Al superar la memoria, el kernel mata el proceso: es el conocido `OOMKilled`, código 137 (128 +
9).

## 3. Sistema de archivos por capas

Una imagen son capas de solo lectura. Al crear el contenedor se añade una de escritura encima, con
*OverlayFS*. Por eso arrancan al instante, y por eso lo que se escribe dentro se pierde al
borrarlo: los datos van en un **volumen**.

## Qué implica

- Comparten el **kernel** del equipo: un contenedor de Linux necesita Linux. En Windows y macOS se
  ejecutan dentro de una máquina virtual.
- El aislamiento es menor que el de una máquina virtual. Un fallo del kernel afecta a todos.
- Estar en el grupo `docker` equivale a ser `root`: se puede montar `/` en un contenedor.

Por eso conviene:

```bash
docker run --rm --read-only --cap-drop=ALL --user 1000:1000 \
    --memory 256m --pids-limit 100 imagen
```

Podman funciona sin un servicio central y, por defecto, sin `root`.

## Buscar problemas

```bash
pid=$(docker inspect -f '{{.State.Pid}}' web)
sudo nsenter -t "$pid" -n ss -tlnp    # ver su red con las herramientas del equipo
```

Para usar Docker en el día a día, sigue su propia ruta.

Sigue con [Proyecto: analizar un registro web](../proyectos/analizar_registros.md).
