# Dockerfile y Docker Compose

## 1. Imagen y contenedor

```text
Dockerfile ──build──▶ Imagen ──run──▶ Contenedor
 (receta)            (plantilla)      (en ejecución)
```

Un contenedor **no es una máquina virtual**: comparte el kernel del anfitrión, por
eso arranca rápido y ocupa menos.

## 2. Un Dockerfile explicado

```dockerfile
FROM node:22-alpine
WORKDIR /app
COPY package*.json ./
RUN npm ci --omit=dev
COPY . .
USER node
EXPOSE 3000
CMD ["node", "server.js"]
```

| Instrucción | Qué hace |
|---|---|
| `FROM` | Imagen de partida |
| `WORKDIR` | Carpeta de trabajo |
| `COPY` | Copia archivos a la imagen |
| `RUN` | Ejecuta algo **al construir** |
| `USER` | Deja de usar root |
| `EXPOSE` | Documenta el puerto; no lo publica |
| `CMD` | Lo que se ejecuta **al arrancar** |

**¿Por qué copiar `package.json` primero?** Docker guarda cada paso en caché. Si
solo cambia tu código, no vuelve a instalar las dependencias.

```bash
docker build -t mi-app .
docker run --rm -p 3000:3000 mi-app
```

Crea también un `.dockerignore` con `node_modules`, `.git` y `.env`.

## 3. Construcción en etapas

Compilas en una imagen grande y entregas una pequeña:

```dockerfile
FROM node:22-alpine AS construir
WORKDIR /app
COPY . .
RUN npm ci && npm run build

FROM nginx:alpine
COPY --from=construir /app/dist /usr/share/nginx/html
```

## 4. Datos que sobreviven

| Tipo | Ejemplo | Úsalo para |
|---|---|---|
| Volumen | `-v datos:/var/lib/postgresql/data` | Bases de datos |
| Bind mount | `-v "$PWD":/app` | Ver tus cambios al desarrollar |

Lo que no esté en uno de los dos se pierde al eliminar el contenedor.

## 5. Varios servicios con Compose

`compose.yaml`:

```yaml
services:
  web:
    build: .
    ports:
      - "3000:3000"
    environment:
      DATABASE_URL: postgres://app:${DB_PASSWORD}@db:5432/app
    depends_on:
      db:
        condition: service_healthy

  db:
    image: postgres:17
    environment:
      POSTGRES_USER: app
      POSTGRES_PASSWORD: ${DB_PASSWORD}
    volumes:
      - datos:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U app"]
      interval: 5s
      retries: 5

volumes:
  datos:
```

`web` encuentra la base de datos por el nombre del servicio: `db`, no `localhost`.
La contraseña se lee del archivo `.env`, que no se sube al repositorio.

```bash
docker compose up -d --build
docker compose logs -f web
docker compose exec db psql -U app
docker compose down        # conserva los volúmenes
```

`docker compose down -v` borra también los volúmenes, **con sus datos**.

## Errores comunes

- Usar `latest` en producción: no sabes qué versión tendrás mañana.
- Meter contraseñas en la imagen: quedan guardadas en sus capas.
- Escuchar en `127.0.0.1` dentro del contenedor: usa `0.0.0.0` o no se podrá
  acceder desde fuera.
