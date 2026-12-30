# Configuración y secretos

La misma imagen debe servir en tu equipo, en pruebas y en producción. Lo que cambia entre
sitios (direcciones, claves, nivel de registro) se da **al arrancar**, no al construir.

## Variables de entorno

```bash
docker run --rm -e IDIOMA=es alpine sh -c 'echo "Idioma: $IDIOMA"'
printf 'IDIOMA=en\nNIVEL=debug\n' > app.env
docker run --rm --env-file app.env alpine env | grep -E 'IDIOMA|NIVEL'
```

## ARG no es ENV

| | `ARG` | `ENV` |
|---|---|---|
| Cuándo existe | al construir | al construir y al ejecutar |
| Se cambia con | `--build-arg` | `-e` |
| Para | la versión de una herramienta | valores por defecto de la aplicación |

```dockerfile
ARG NODE=24
FROM node:${NODE}-alpine
ENV PUERTO=3000
CMD ["node", "servidor.js"]
```

**Ninguno sirve para secretos:** los dos quedan escritos en la imagen y se leen con
`docker history` o `docker inspect`.

## Secretos al ejecutar

En Compose, un secreto llega como archivo en `/run/secrets/`, no como variable:

```yaml
services:
  bd:
    image: postgres:18-alpine
    environment:
      POSTGRES_PASSWORD_FILE: /run/secrets/clave_bd
    secrets: [clave_bd]

secrets:
  clave_bd:
    file: ./clave_bd.txt
```

Muchas imágenes oficiales aceptan `…_FILE`. Un archivo no aparece en `docker inspect` ni lo
heredan los procesos hijos.

## Secretos al construir

Para descargar un paquete privado sin dejar el token en una capa:

```dockerfile
# syntax=docker/dockerfile:1
FROM node:24-alpine
WORKDIR /app
COPY package*.json ./
RUN --mount=type=secret,id=npmrc,target=/root/.npmrc npm ci
```

```text
docker build --secret id=npmrc,src=$HOME/.npmrc .
```

## .env en Compose

Compose lee el `.env` de su carpeta para sustituir `${VARIABLE}` **en el archivo YAML**. No llega
solo a los contenedores: para eso está `env_file`.

```text
${PUERTO:-8080}                     usa 8080 si no está definida
${CLAVE:?falta la variable CLAVE}   se niega a arrancar sin ella
```

`docker compose config` enseña el resultado final, ya sustituido.

## Error común

Copiar el `.env` dentro de la imagen con `COPY . .`. Añade `.env`, `.git` y `node_modules` a
`.dockerignore`, y sube al repositorio solo un `.env.example` sin valores reales.

Sigue con [imágenes pequeñas y rápidas](optimizar_imagenes.md).
