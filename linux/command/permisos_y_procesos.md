# Permisos, procesos y servicios

## 1. Leer los permisos

```text
-rwxr-xr--  1 ada devs  script.sh
 │  │  └─ otros:   r--  (4)
 │  └──── grupo:   r-x  (5)
 └─────── dueño:   rwx  (7)
```

| Letra | Valor | En un archivo | En un directorio |
|---|---|---|---|
| `r` | 4 | Leerlo | Listar su contenido |
| `w` | 2 | Modificarlo | Crear y borrar dentro |
| `x` | 1 | Ejecutarlo | Entrar en él |

Se suman: `7` es `rwx`, `6` es `rw-`, `5` es `r-x`.

```bash
chmod 754 script.sh        # con números
chmod u+x script.sh        # con letras: añade ejecución al dueño
sudo chown ada:devs script.sh
```

| Uso habitual | Permiso |
|---|---|
| Archivo normal | `644` |
| Directorio o script | `755` |
| Clave SSH privada | `600` |

Evita `chmod 777`: permite que cualquier usuario modifique el archivo.

## 2. Procesos

```bash
ps aux | grep nginx   # buscar un proceso
top                   # verlos en vivo
kill 1234             # pedir que termine (SIGTERM)
kill -9 1234          # forzarlo, solo si no responde (SIGKILL)
```

| Acción | Cómo |
|---|---|
| Ejecutar en segundo plano | `comando &` |
| Pausar el actual | `Ctrl+Z` |
| Continuarlo en segundo plano | `bg` |
| Traerlo de vuelta | `fg` |
| Ver los de esta terminal | `jobs` |

## 3. Servicios con systemd

```bash
systemctl status nginx
sudo systemctl start nginx
sudo systemctl enable --now nginx   # iniciar ahora y en cada arranque
journalctl -u nginx -f              # ver sus logs en vivo
```

## 4. Tuberías y redirecciones

| Símbolo | Efecto |
|---|---|
| `a \| b` | La salida de `a` entra en `b` |
| `> archivo` | Guarda y **reemplaza** el contenido |
| `>> archivo` | Añade al final |
| `2> errores.txt` | Guarda solo los errores |
| `a && b` | Ejecuta `b` solo si `a` salió bien |

```bash
# Las 5 IP con más peticiones de un log
awk '{print $1}' access.log | sort | uniq -c | sort -rn | head -5
```

## 5. Espacio en disco

```bash
df -h                 # espacio por partición
du -sh * | sort -h    # qué ocupa más en esta carpeta
```
