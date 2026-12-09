# Comandos para GNU/Linux

Referencia rápida de comandos comunes. Verifica flags y opciones con `man <comando>` en tu distribución.

## Información del sistema

1. `arch`: mostrar la arquitectura de la máquina.
2. `uname -m`: mostrar la arquitectura de la máquina.
3. `uname -r`: mostrar la versión del kernel usado.
4. `dmidecode -q`: mostrar los componentes (hardware) del sistema.
5. `hdparm -i /dev/hda`: mostrar las características de un disco duro.
6. `hdparm -tT /dev/sda`: realizar prueba de lectura en un disco duro.
7. `cat /proc/cpuinfo`: mostrar información de la CPU.
8. `cat /proc/interrupts`: mostrar las interrupciones.
9. `cat /proc/meminfo`: verificar el uso de memoria.
10. `cat /proc/swaps`: mostrar ficheros swap.
11. `cat /proc/version`: mostrar la versión del kernel.
12. `cat /proc/net/dev`: mostrar adaptadores de red y estadísticas.
13. `cat /proc/mounts`: mostrar el sistema de ficheros montado.
14. `lspci -tv`: mostrar los dispositivos PCI.
15. `lsusb -tv`: mostrar los dispositivos USB.
16. `date`: mostrar la fecha del sistema.
17. `cal 2011`: mostrar el almanaque de 2011.
18. `cal 07 2011`: mostrar el almanaque para el mes julio de 2011.
19. `date 041217002011.00`: colocar (declarar, ajustar) fecha y hora.
20. `clock -w`: guardar los cambios de fecha en la BIOS.

## Apagar, reiniciar o cerrar sesión

1. `shutdown -h now`: apagar el sistema.
2. `init 0`: apagar el sistema.
3. `telinit 0`: apagar el sistema.
4. `halt`: apagar el sistema.
5. `shutdown -h hours:minutes &`: apagado planificado del sistema.
6. `shutdown -c`: cancelar un apagado planificado del sistema.
7. `shutdown -r now`: reiniciar.
8. `reboot`: reiniciar.
9. `logout`: cerrar sesión.

## Archivos y directorios

1. `cd /home`: entrar en el directorio `/home`.
2. `cd ..`: retroceder un nivel.
3. `cd ../..`: retroceder 2 niveles.
4. `cd`: ir al directorio personal.
5. `cd ~user1`: ir al directorio de `user1`.
6. `cd -`: ir al directorio anterior.
7. `pwd`: mostrar el directorio de trabajo actual.
8. `ls`: listar ficheros de un directorio.
9. `ls -F`: listar indicando tipo (/, *, @, etc.).
10. `ls -l`: mostrar detalles de ficheros y carpetas.
11. `ls -a`: mostrar ficheros ocultos.
12. `ls *[0-9]*`: mostrar nombres que contienen números.
13. `tree`: mostrar ficheros y carpetas en forma de árbol.
14. `mkdir dir1`: crear una carpeta.
15. `mkdir dir1 dir2`: crear dos carpetas a la vez.
16. `mkdir -p /tmp/dir1/dir2`: crear un árbol de directorios.
17. `rm -f file1`: borrar el fichero `file1`.
18. `rmdir dir1`: borrar una carpeta vacía.
19. `rm -rf dir1`: eliminar una carpeta y su contenido de forma recursiva.
20. `rm -rf dir1 dir2`: borrar dos carpetas con su contenido.
21. `mv dir1 new_dir`: renombrar o mover un fichero o carpeta.
22. `cp file1 file2`: copiar un fichero.
23. `cp dir/* .`: copiar los ficheros de un directorio al directorio actual.
24. `cp -a /tmp/dir1 .`: copiar un directorio al directorio actual.
25. `ln -s file1 lnk1`: crear un enlace simbólico.
26. `ln file1 lnk1`: crear un enlace físico.
27. `touch -t 0712250000 file1`: modificar la marca de tiempo de un fichero.
28. `file file1`: mostrar el tipo de un fichero.

## Encontrar archivos

1. `find / -name file1`: buscar fichero o directorio desde la raíz.
2. `find / -user user1`: buscar ficheros pertenecientes a `user1`.
3. `find /home/user1 -name '*.bin'`: buscar ficheros `.bin` en un directorio.
4. `find /usr/bin -type f -atime +100`: binarios no usados en los últimos 100 días.
5. `find /usr/bin -type f -mtime -10`: ficheros creados o cambiados en los últimos 10 días.
6. `find / -name '*.rpm' -exec chmod 755 '{}' \;`: buscar `.rpm` y cambiar permisos.
7. `find / -xdev -name '*.rpm'`: buscar `.rpm` sin cruzar otros sistemas de ficheros.
8. `locate '*.ps'`: buscar por nombre usando la base de `updatedb`.
9. `whereis halt`: mostrar ubicación de binario, fuente y man page.
10. `which halt`: mostrar la ruta del ejecutable que se usará.
