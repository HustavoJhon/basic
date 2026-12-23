# Hardening básico de un equipo Linux

*Hardening* es reducir las formas en que se puede atacar un sistema. Cinco pasos,
del más importante al más avanzado.

## 1. Actualizar

```bash
sudo apt update && sudo apt upgrade   # Debian, Ubuntu
sudo pacman -Syu                      # Arch
```

## 2. Proteger SSH

Crea una clave en tu ordenador y cópiala al servidor:

```bash
ssh-keygen -t ed25519
ssh-copy-id usuario@servidor
```

**Comprueba que entras con la clave** y, solo después, edita
`/etc/ssh/sshd_config`:

```text
PermitRootLogin no
PasswordAuthentication no
```

```bash
sudo sshd -t                  # valida la configuración
sudo systemctl reload sshd    # en Debian y Ubuntu el servicio es «ssh»
```

No cierres la sesión actual hasta probar una nueva: si algo falla, es tu forma de
arreglarlo.

## 3. Cortafuegos con ufw

```bash
sudo ufw default deny incoming
sudo ufw default allow outgoing
sudo ufw allow ssh       # antes de activar, si estás conectado por SSH
sudo ufw enable
sudo ufw status verbose
```

Docker escribe sus propias reglas, así que un puerto publicado con `-p` puede
quedar accesible aunque ufw lo bloquee. Para uso local, publica en
`127.0.0.1:8080:80`.

## 4. Revisar qué está expuesto y qué pasó

```bash
sudo ss -tulpn                        # puertos en escucha
systemctl list-units --type=service --state=running
journalctl -p err -b                  # errores desde el arranque
last                                  # inicios de sesión
sudo lastb                            # intentos fallidos
```

Desactiva lo que no uses: `sudo systemctl disable --now servicio`.

## 5. Copias de seguridad

Regla **3-2-1**: 3 copias, en 2 soportes distintos, 1 fuera de casa.

```bash
rsync -a --dry-run ~/Documentos/ /mnt/copia/Documentos/   # simulacro
rsync -a ~/Documentos/ /mnt/copia/Documentos/
```

Una copia que nunca has intentado restaurar no es todavía una copia fiable.

## Lista de comprobación

- [ ] Sistema actualizado.
- [ ] SSH solo con clave y sin root.
- [ ] Cortafuegos activo.
- [ ] Sin servicios innecesarios.
- [ ] Copia de seguridad probada.
- [ ] Disco cifrado (LUKS) en portátiles.
