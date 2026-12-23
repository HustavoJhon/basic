# Seguridad en Linux

Notas introductorias sobre seguridad y laboratorio personal.

## Orden de lectura

1. [Guía de inicio](init.md): áreas de estudio y recursos.
2. [Hardening](hardening.md): SSH, cortafuegos, actualizaciones y copias.
3. [Herramientas](IntroduccionCiberseguridad.md): extensiones y enlaces de consulta.

> Practica solo en tus propios equipos, en laboratorios o con permiso escrito.

## Laboratorio básico

1. [VirtualBox](https://www.virtualbox.org/) para virtualización.
2. [Kali Linux](https://www.kali.org/) como distro de pruebas.
   - Ejemplo de red: adaptador puente (USB Wi-Fi).
3. Repasar comandos básicos de Linux: [Command Line Cheat Sheet](https://www.git-tower.com/blog/command-line-cheat-sheet/).

## Buenas prácticas básicas

- Mantén el sistema y paquetes actualizados.
- Usa cuentas sin privilegios y `sudo` solo cuando haga falta.
- Revisa permisos de archivos y servicios expuestos.
- Usa claves SSH en lugar de contraseñas cuando sea posible.
- Haz copias de seguridad y prueba restauraciones.

## Los tres objetivos: la tríada CIA

| Objetivo | Significa | Ejemplo de protección |
|---|---|---|
| Confidencialidad | Solo lee quien debe | Cifrado, permisos |
| Integridad | Nadie altera los datos sin que se note | Hashes, firmas |
| Disponibilidad | Funciona cuando se necesita | Copias, redundancia |

## Ataques frecuentes

| Ataque | En qué consiste | Defensa principal |
|---|---|---|
| Phishing | Engañar para obtener datos | Comprobar el dominio y usar passkeys o 2FA |
| Fuerza bruta | Probar muchas contraseñas | Contraseñas largas, límite de intentos |
| Ransomware | Cifrar archivos y pedir rescate | Copias desconectadas del equipo |
| Inyección SQL | Alterar consultas | Consultas preparadas |
| Denegación de servicio | Saturar un servicio | Límites, red de distribución |
