# El sistema va lento: ¿por qué?

Hay cuatro recursos: procesador, memoria, disco y red. Averigua **cuál** falta antes de tocar
nada.

## Un vistazo

```bash
uptime          # carga media de 1, 5 y 15 minutos
free -h         # memoria
vmstat 1 5      # todo, cinco veces
top             # por proceso: P ordena por CPU, M por memoria
```

## Procesador

La **carga** cuenta los procesos que se ejecutan o esperan procesador o disco. Compárala con los
núcleos que da `nproc`: una carga de 4 es normal con 8 núcleos y excesiva con 2.

En `top`, la línea `%Cpu` dice en qué se va el tiempo:

| Campo | Significa |
|---|---|
| `us` | Programas |
| `sy` | El kernel |
| `wa` | Esperando al disco |
| `st` | Tiempo que se queda el anfitrión, en una máquina virtual |

Carga alta con poca CPU y mucho `wa` apunta al disco.

## Memoria

```console
$ free -h
               total        used        free      shared  buff/cache   available
Mem:            15Gi       6.1Gi       1.2Gi       420Mi       8.6Gi       9.3Gi
Swap:          4.0Gi          0B       4.0Gi
```

Mira **`available`**, no `free`: Linux usa la memoria libre como caché de disco y la devuelve
cuando hace falta.

Usar algo de *swap* no es grave. Que se lea y se escriba sin parar, sí: se ve en las columnas `si`
y `so` de `vmstat`.

Si la memoria se agota, el kernel mata un proceso, el *OOM killer*:

```bash
journalctl -k | grep -i 'out of memory'
```

## Disco

```bash
iostat -xz 1        # paquete sysstat: %util y tiempos de espera
sudo iotop -o       # qué procesos leen y escriben
```

## Presión

`/proc/pressure/` dice qué parte del tiempo hubo procesos esperando un recurso. Es la señal más
directa:

```console
$ cat /proc/pressure/memory
some avg10=0.00 avg60=0.12 avg300=0.05 total=184223
full avg10=0.00 avg60=0.08 avg300=0.03 total=120411
```

`avg10` es el porcentaje de los últimos 10 segundos.

## Medir un programa

```bash
#!/usr/bin/env bash
for i in {1..20000}; do x=$((i * i)); done
sleep 0.2
```

```bash
time ./lento.sh
```

`real` es el tiempo total, `user` el de cálculo y `sys` el del kernel. Si `real` es mucho mayor
que los otros dos, el programa estaba **esperando**.

Para ver qué hace: `strace -c ./programa` cuenta las llamadas al sistema y `perf top` muestra las
funciones que más CPU usan.

## Poner límites

```bash
systemd-run --user --scope -p MemoryMax=1G -p CPUQuota=50% ./programa
```

## Método

1. ¿Qué recurso está al límite?
2. ¿Qué proceso lo usa?
3. ¿Desde cuándo? ¿Qué cambió entonces?
4. Cambia **una** cosa y vuelve a medir.

Sigue con [Redes: direcciones, rutas y nombres](../red/basica.md).
