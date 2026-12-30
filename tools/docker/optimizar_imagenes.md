# Imágenes pequeñas y construcción rápida

## Cómo funciona la caché

Cada instrucción crea una **capa**. Si no ha cambiado nada, Docker reutiliza la anterior. En
cuanto una cambia, **todas las siguientes** se repiten. El orden importa:

```dockerfile
# Lento: cualquier cambio en el código reinstala todo.
FROM node:24-alpine
WORKDIR /app
COPY . .
RUN npm ci
```

```dockerfile
# Rápido: las dependencias solo se instalan si cambia package.json.
FROM node:24-alpine
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
```

**De lo que menos cambia a lo que más.**

## .dockerignore

Lo que hay en la carpeta se envía al construir. Sin este archivo viajan `.git` y
`node_modules`, se rompe la caché sin motivo y puede colarse un secreto:

```text
.git
node_modules
dist
.env*
*.log
```

## Borrar en la misma capa

Una capa no puede reducir a la anterior: lo que se borra después sigue ocupando.

```dockerfile
FROM debian:13-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends curl \
 && rm -rf /var/lib/apt/lists/*
```

## Etapas

Se compila con todas las herramientas y se copia solo el resultado:

```dockerfile
FROM golang:1.26 AS compilar
WORKDIR /src
COPY . .
RUN CGO_ENABLED=0 go build -o /app .

FROM scratch
COPY --from=compilar /app /app
USER 65534
ENTRYPOINT ["/app"]
```

La primera imagen ocupa cientos de megas; la final, lo que ocupe el programa.

## Elegir la base

| Base | A favor | En contra |
|---|---|---|
| `debian`, `ubuntu` | lo compatible con todo | grande |
| `-slim` | buen equilibrio | faltan utilidades |
| `-alpine` | muy pequeña | usa `musl`: algún paquete compilado falla o va más lento |
| distroless, `scratch` | casi nada que atacar | sin terminal para depurar |

## Caché de descargas

```dockerfile
# syntax=docker/dockerfile:1
FROM python:3.12-slim
WORKDIR /app
COPY requirements.txt .
RUN --mount=type=cache,target=/root/.cache/pip pip install -r requirements.txt
```

La carpeta se conserva entre construcciones y no queda en la imagen.

## Ver qué ocupa

```bash
docker images --format 'table {{.Repository}}\t{{.Tag}}\t{{.Size}}' | head -n 5
docker history --format 'table {{.Size}}\t{{.CreatedBy}}' alpine
```

## Error común

Optimizar solo el tamaño. Que el equipo espere ocho minutos en cada cambio cuesta más que 50 MB:
empieza por el orden de las capas.

Sigue con [Compose](compose.md).
