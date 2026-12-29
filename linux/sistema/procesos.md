# Procesos y señales

Un **proceso** es un programa en ejecución. Tiene un número, el PID, y un padre que lo creó.

```console
$ sleep 300 &
$ ps -o pid,ppid,stat,comm --ppid $$
    PID    PPID STAT COMMAND
      4       2 S    sleep
      6       2 R    ps
$ pgrep -a sleep
4 sleep 300
```

`$$` es el PID de la propia shell, así que se ven sus procesos hijos.

| Comando | Para |
|---|---|
| `ps aux` | Todos los procesos, con usuario, CPU y memoria |
| `ps -ef --forest` | En forma de árbol |
| `pgrep -a nombre` | Encontrar por nombre |
| `top`, `htop`, `btop` | Verlos en vivo |

En `STAT`, `R` es en ejecución, `S` en espera, `D` esperando al disco, `T` detenido y `Z` zombi:
ha terminado, pero su padre aún no lo ha recogido.

## Señales

`kill` envía un mensaje al proceso. No siempre lo mata:

| Señal | Número | Efecto |
|---|---|---|
| `TERM` | 15 | «Termina, por favor». Es la predeterminada |
| `INT` | 2 | La de `Ctrl+C` |
| `HUP` | 1 | Muchos servicios releen su configuración |
| `STOP` / `CONT` | 19 / 18 | Pausar y continuar |
| `KILL` | 9 | Lo elimina el sistema: el programa no se entera |

```console
$ kill %1
$ wait %1; echo "terminó con $?"
terminó con 143
```

Un proceso terminado por una señal devuelve 128 más su número: 143 es 128 + 15.

Empieza siempre por `TERM`. Con `KILL` el programa no puede guardar datos ni borrar sus archivos
temporales. `pkill nombre` envía la señal por nombre; comprueba antes con `pgrep -a`.

## Segundo plano

| Escribe | Efecto |
|---|---|
| `comando &` | Lo lanza en segundo plano |
| `Ctrl+Z` | Pausa el actual |
| `jobs` | Los de esta terminal |
| `bg %1` / `fg %1` | Continuarlo detrás o delante |

Al cerrar la terminal, sus procesos suelen recibir `HUP` y terminan. Para evitarlo usa
`nohup comando &`, o mejor `tmux`: conserva la sesión y puedes volver a ella.

## Prioridad

`nice -n 10 comando` lo ejecuta cediendo el paso a los demás. Va de -20, la mayor prioridad, a 19;
bajar de 0 exige permisos.

## Qué usa un proceso

```console
$ sleep 60 &
$ ls -l /proc/$!/cwd | cut -d' ' -f9-
/proc/12/cwd -> /home/ana
$ tr '\0' ' ' < /proc/$!/cmdline; echo
sleep 60 
$ kill $!
```

`lsof -p PID` muestra sus archivos abiertos, y `lsof archivo`, quién lo está usando.

Sigue con [Vim](../vim/README.md).
