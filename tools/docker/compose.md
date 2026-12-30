# Compose a fondo

Compose describe varios contenedores en un archivo y los trata como uno: se levantan, se
actualizan y se borran juntos.

```yaml
name: tienda

services:
  api:
    build: .
    ports:
      - "127.0.0.1:8080:3000"
    environment:
      DB_URL: postgres://app:local@bd:5432/tienda
    depends_on:
      bd:
        condition: service_healthy
    restart: unless-stopped

  bd:
    image: postgres:18-alpine
    environment:
      POSTGRES_USER: app
      POSTGRES_PASSWORD: local
      POSTGRES_DB: tienda
    volumes:
      - datos:/var/lib/postgresql
      - ./esquema.sql:/docker-entrypoint-initdb.d/esquema.sql:ro
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U app -d tienda"]
      interval: 5s
      timeout: 3s
      retries: 10

volumes:
  datos:
```

- La API llega a la base de datos por su nombre, `bd`. Compose crea la red.
- La base de datos no publica puertos: solo la ve la API.
- `esquema.sql` se ejecuta **solo la primera vez**, con el volumen vacío.

## Arrancado no es listo

`depends_on` a secas espera a que el contenedor **exista**, no a que PostgreSQL acepte conexiones.
Con `healthcheck` y `condition: service_healthy` espera de verdad. Aun así, la aplicación debería
reintentar: la base de datos también puede reiniciarse a media tarde.

## Órdenes de cada día

| Orden | Hace |
|---|---|
| `docker compose up -d --build` | construye y levanta |
| `docker compose ps` | estado y salud |
| `docker compose logs -f api` | seguir un servicio |
| `docker compose exec bd psql -U app tienda` | entrar en uno que ya corre |
| `docker compose run --rm api npm test` | una tarea suelta en uno nuevo |
| `docker compose down` | borra contenedores y red; **conserva** los volúmenes |
| `docker compose config` | valida y enseña el archivo resultante |

## Desarrollo sin reconstruir

```yaml
services:
  api:
    build: .
    develop:
      watch:
        - action: sync
          path: ./src
          target: /app/src
        - action: rebuild
          path: package.json
```

Con `docker compose watch`, los cambios en `src` se copian al momento y uno en `package.json`
reconstruye la imagen.

## Variantes

`compose.override.yaml` se aplica solo encima de `compose.yaml`: ideal para lo que es únicamente de
desarrollo. En producción se indican los archivos a mano:
`docker compose -f compose.yaml -f compose.prod.yaml up -d`.

Los **perfiles** dejan servicios opcionales apagados hasta que se piden: `profiles: [correo]` y
`docker compose --profile correo up`.

## Error común

Cambiar el código, hacer `docker compose up -d` y no ver el cambio: sigue usando la imagen de
antes. Falta `--build`. Si lo que cambiaste es `esquema.sql`, recuerda que no se repite con datos
ya creados.

Sigue con [encontrar fallos](depurar.md).
