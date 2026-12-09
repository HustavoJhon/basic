# Seguridad en Linux

Notas introductorias sobre seguridad y laboratorio personal.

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

## Temas para profundizar

- Hardening de SSH.
- Firewall (`ufw`, `nftables`).
- Auditoría de logs (`journalctl`).
- Cifrado de disco y backups.
