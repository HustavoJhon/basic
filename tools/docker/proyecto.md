# Proyecto: una API con su base de datos

Un contador de visitas con Python y PostgreSQL, preparado como se haría en un proyecto real:
imagen pequeña, sin `root`, con comprobación de salud y datos que sobreviven.

```text
visitas/
├── app.py
├── requirements.txt
├── Dockerfile
├── .dockerignore
├── compose.yaml
└── clave_bd.txt      ← no se sube a Git
```

## app.py

```python
import os
import signal
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import psycopg

CLAVE = Path(os.environ["DB_PASSWORD_FILE"]).read_text().strip()
CONEXION = {
    "host": os.environ["DB_HOST"],
    "dbname": "visitas",
    "user": "app",
    "password": CLAVE,
    "connect_timeout": 3,
}


class Peticion(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/vivo":
            return self.responder(200, "ok")
        try:
            with psycopg.connect(**CONEXION) as bd:
                bd.execute("CREATE TABLE IF NOT EXISTS visitas (momento timestamptz)")
                bd.execute("INSERT INTO visitas VALUES (now())")
                total = bd.execute("SELECT count(*) FROM visitas").fetchone()[0]
        except psycopg.OperationalError as error:
            print(error, file=sys.stderr)
            return self.responder(503, "base de datos no disponible")
        self.responder(200, f"Visitas: {total}")

    def responder(self, estado, texto):
        self.send_response(estado)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.end_headers()
        self.wfile.write(texto.encode())


# `docker stop` envía SIGTERM; sin esto, Docker espera 10 s y lo mata.
signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
ThreadingHTTPServer(("0.0.0.0", 8000), Peticion).serve_forever()
```

## requirements.txt

```text
psycopg[binary]>=3.2,<4
```

## Dockerfile

```dockerfile
FROM python:3.12-slim
WORKDIR /app
ENV PYTHONUNBUFFERED=1
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY app.py .
USER 1000
EXPOSE 8000
HEALTHCHECK --interval=10s --timeout=3s CMD \
  ["python", "-c", "import urllib.request as u; u.urlopen('http://localhost:8000/vivo')"]
CMD ["python", "app.py"]
```

`CMD` con corchetes ejecuta Python directamente. Escrito sin ellos lo envolvería una terminal, que
no le pasa la señal de parada.

## compose.yaml

```yaml
services:
  web:
    build: .
    ports: ["127.0.0.1:8000:8000"]
    environment:
      DB_HOST: bd
      DB_PASSWORD_FILE: /run/secrets/clave_bd
    secrets: [clave_bd]
    read_only: true
    cap_drop: [ALL]
    mem_limit: 128m
    depends_on:
      bd: { condition: service_healthy }

  bd:
    image: postgres:18-alpine
    environment:
      POSTGRES_USER: app
      POSTGRES_DB: visitas
      POSTGRES_PASSWORD_FILE: /run/secrets/clave_bd
    secrets: [clave_bd]
    volumes: ["datos:/var/lib/postgresql"]
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U app -d visitas"]
      interval: 3s
      retries: 10

secrets:
  clave_bd:
    file: ./clave_bd.txt

volumes:
  datos:
```

## Probarlo

```text
openssl rand -hex 16 > clave_bd.txt
docker compose up -d --build
curl localhost:8000          → Visitas: 1
curl localhost:8000          → Visitas: 2
docker compose down
docker compose up -d
curl localhost:8000          → Visitas: 3     los datos siguen
docker compose stop bd
curl -i localhost:8000       → 503, y la web sigue en pie
docker compose down -v       ahora sí, borra los datos
```

## Ampliaciones

1. Añade `.dockerignore` y comprueba que `clave_bd.txt` no acaba en la imagen.
2. Pon Caddy delante, con HTTPS, y deja de publicar el puerto 8000.
3. Programa una copia diaria con `pg_dump`.
4. Publica la imagen desde [GitHub Actions](registros.md).
5. Abrir una conexión en cada visita es lento: usa `psycopg_pool`.
