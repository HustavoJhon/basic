# Linux

Apuntes y referencias para administración y uso diario de Linux.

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

## Orden de lectura

Son 45 lecciones. Los comandos de los ejemplos se pueden probar sin riesgo en una carpeta vacía;
los que cambian el sistema llevan `sudo`.

### Fundamentos

1. Las piezas de un sistema Linux: este documento, kernel, distribución, shell y directorios principales.
2. [La terminal y la ayuda](terminal/terminal.md): partes de un comando, manuales y teclas útiles.
3. [Rutas y directorios](terminal/rutas.md): moverse por el sistema de archivos.
4. [Comandos esenciales](command/README.md): información del sistema, archivos y búsqueda.
5. [Crear, copiar, mover y borrar](terminal/archivos.md): trabajar con archivos y enlaces.
6. [Comodines y comillas](terminal/comodines.md): lo que hace la shell antes de ejecutar.
7. [Leer archivos](terminal/leer.md): ver, seguir y comparar su contenido.

### Procesar texto

8. [Tuberías y redirecciones](texto/tuberias.md): encadenar comandos pequeños.
9. [Buscar con grep](texto/grep.md): encontrar líneas y expresiones regulares.
10. [Ordenar, contar y recortar](texto/filtros.md): sort, uniq, cut, tr y comm.
11. [Cambiar texto con sed](texto/sed.md): sustituir, borrar y seleccionar líneas.
12. [Columnas con awk](texto/awk.md): filtrar, sumar y agrupar por columnas.
13. [Encontrar archivos](texto/find.md): buscar y actuar con find y xargs.

### Permisos y procesos

14. [Usuarios, grupos y sudo](sistema/usuarios.md): quién eres y qué puedes hacer.
15. [Permisos](sistema/permisos.md): quién puede leer, escribir y ejecutar.
16. [Permisos especiales](sistema/permisos_especiales.md): umask, setuid, directorios compartidos y ACL.
17. [Procesos](sistema/procesos.md): ver y controlar lo que se está ejecutando.

### Editar en la terminal

18. [Vim](vim/README.md): modos, movimientos y el lenguaje verbo + objeto.

### Scripts de Bash

19. [Tu primer script](scripts/primer_script.md): variables, cuentas y entorno.
20. [Condiciones](scripts/condiciones.md): decidir con if, [[ ]] y case.
21. [Bucles](scripts/bucles.md): repetir con archivos, líneas y números.
22. [Argumentos y funciones](scripts/funciones.md): recibir datos y repartir el trabajo.
23. [Texto y listas en Bash](scripts/expansiones.md): cortar textos, listas y diccionarios.
24. [Scripts que no fallan en silencio](scripts/robustos.md): errores, limpieza y archivos a medias.

### Administración

25. [Instalar y actualizar programas](sistema/paquetes.md): gestores de paquetes y otras formas.
26. [Servicios con systemd](sistema/servicios.md): arrancar, detener y crear servicios.
27. [Registros](sistema/registros.md): saber qué ha pasado con journalctl y /var/log.
28. [Programar tareas](sistema/programar.md): cron, temporizadores y cerrojos.
29. [Discos y montaje](sistema/discos.md): particiones, espacio y fstab.
30. [Cómo arranca Linux](sistema/arranque.md): de la UEFI al inicio de sesión, y cómo repararlo.
31. [Arranque dual](command/Dual_Boot/README.md): convivir con otro sistema y reparar el arranque.
32. [Comprimir y hacer copias](sistema/copias.md): tar, rsync y copias con versiones.
33. [Rendimiento del sistema](sistema/recursos.md): averiguar qué recurso falta.

### Redes

34. [Direcciones, rutas y nombres](red/basica.md): cómo se llega a otro equipo y cómo diagnosticarlo.
35. [LAN, Wi-Fi y Samba](command/LAN%20Wi-Fi%20SAMBA%20IP/readme.md): configurar y diagnosticar una conexión.
36. [Puertos, conexiones y curl](red/conexiones.md): qué escucha, quién conecta y qué responde.
37. [SSH](red/ssh.md): claves, configuración, copias y túneles.
38. [Cortafuegos con iptables](command/LAN%20Wi-Fi%20SAMBA%20IP/ip.md): decidir qué tráfico entra y sale.

### Seguridad

39. [Principios de seguridad](security/README.md): confidencialidad, integridad y disponibilidad.
40. [Introducción a la ciberseguridad](security/IntroduccionCiberseguridad.md): qué estudiar y en qué orden.
41. [Hardening básico](security/hardening.md): reducir la superficie de ataque.
42. [Hashes, firmas y cifrado](sistema/cifrado.md): comprobar, proteger y demostrar quién.
43. [Contenedores por dentro](sistema/contenedores.md): namespaces, cgroups y capas.

### Proyectos

44. [Analizar un registro web](proyectos/analizar_registros.md): de unas órdenes sueltas a una herramienta.
45. [Copias con versiones](proyectos/copias_seguridad.md): un script fiable, comprobado y programado.

Además: [resumen de permisos, procesos y servicios](command/permisos_y_procesos.md).
