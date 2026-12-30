# Seguridad en contenedores

Un contenedor **aísla, pero no es una máquina virtual**: comparte el kernel con el equipo. Un
proceso `root` dentro que consiga escapar es `root` fuera.

## 1. No ser root

```bash
docker run --rm alpine id -u
docker run --rm --user 1000:1000 alpine id -u
```

```text
0
1000
```

En el Dockerfile:

```dockerfile
FROM node:24-alpine
WORKDIR /app
COPY --chown=node:node . .
USER node
CMD ["node", "servidor.js"]
```

`USER` va después de instalar, que sí necesita permisos.

## 2. Quitar lo que no usa

```bash
docker run --rm --read-only --tmpfs /tmp alpine sh -c 'touch /tmp/si && touch /no'
docker run --rm --cap-drop ALL --security-opt no-new-privileges alpine id -u
```

El primero falla al escribir fuera de `/tmp`: `Read-only file system`.

| Opción | Efecto |
|---|---|
| `--read-only` | el disco del contenedor no se puede modificar |
| `--cap-drop ALL` | sin privilegios especiales del kernel; se añaden los justos con `--cap-add` |
| `--security-opt no-new-privileges` | ningún programa puede ganar permisos |
| `--network none` | sin red |

## 3. Poner límites

Sin límites, un contenedor puede dejar sin memoria a toda la máquina.

```bash
docker run --rm --memory 64m --cpus 0.5 --pids-limit 100 alpine cat /sys/fs/cgroup/memory.max
```

```text
67108864
```

## En Compose

```yaml
services:
  api:
    image: ghcr.io/ada/tienda:1.4.2
    user: "1000:1000"
    read_only: true
    tmpfs: [/tmp]
    cap_drop: [ALL]
    security_opt: ["no-new-privileges:true"]
    mem_limit: 256m
    cpus: 0.5
    pids_limit: 100
```

## 4. Imágenes de confianza y al día

- Oficiales o de editores verificados. Cualquiera puede publicar `nginx-optimizado`.
- `trivy image mi-imagen` o `docker scout cves mi-imagen` buscan fallos conocidos.
- **Reconstruir con frecuencia**, aunque no cambie tu código: los parches vienen en la base.
- Cuantas menos cosas dentro, menos que actualizar.

## 5. Tres puertas que no se abren

- `--privileged`: desactiva casi todo el aislamiento.
- Montar `/var/run/docker.sock`: da el control del equipo.
- Pertenecer al grupo `docker` equivale a ser `root`. Existe el modo **rootless**, en el que el
  propio Docker funciona sin privilegios.

## Error común

Usar `--privileged` porque «así funciona». Casi siempre falta una sola capacidad o un dispositivo:
lee el error y concede solo eso.

Sigue con [publicar imágenes](registros.md).
