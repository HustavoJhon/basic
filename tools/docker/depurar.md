# Encontrar fallos en contenedores

## Se cierra nada más arrancar

Un contenedor vive lo que vive su proceso principal. Empieza por ver cómo terminó:

```bash
docker run --name roto alpine sh -c 'echo "falta DB_URL" >&2; exit 3'
docker ps -a --filter name=roto --format '{{.Names}}: {{.Status}}'
docker logs roto
docker inspect roto --format 'código {{.State.ExitCode}}, sin memoria {{.State.OOMKilled}}'
docker rm roto
```

| Código | Suele significar |
|---|---|
| 0 | terminó bien: no había nada que lo mantuviera vivo |
| 1, 2, 3… | error de la aplicación: lee los registros |
| 125 | falló el propio `docker run` |
| 126, 127 | la orden no se puede ejecutar o no existe |
| 137 | lo mataron: sin memoria, o `docker stop` tras agotar la espera |
| 143 | se le pidió terminar y obedeció |

## Entrar a mirar

```bash
docker run -d --name web nginx:alpine
docker exec web ls /usr/share/nginx/html
docker exec web cat /etc/os-release | head -n 2
docker top web
docker diff web | head -n 5
docker rm -f web
```

Con `docker exec -it web sh` abres una terminal. Si no arranca, entra en la imagen cambiando el
programa: `docker run --rm -it --entrypoint sh mi-imagen`.

`docker cp web:/etc/nginx/nginx.conf .` saca un archivo aunque el contenedor esté parado.

## No tiene ni terminal

Las imágenes `scratch` o distroless no traen `sh`. Se añade otro contenedor que comparta su red y
sus procesos:

```text
docker run --rm -it --network container:web --pid container:web alpine sh
```

## No me puedo conectar

De dentro hacia fuera, para saber en qué tramo se corta:

1. ¿Escucha? `docker exec web netstat -tln`. Debe decir `0.0.0.0`, no `127.0.0.1`.
2. ¿Responde a otro contenedor de su red?
3. ¿Está publicado? `docker port web`.

## Va lento o crece

`docker stats --no-stream` da memoria y procesador de cada uno. `docker events` cuenta en directo
qué se crea, se muere o se queda sin memoria.

## Construcción que falla

- `docker build --progress=plain .` enseña toda la salida.
- `docker build --no-cache .` descarta que sea una capa vieja.
- `docker build --target compilar -t prueba .` se queda en esa etapa para entrar a mirar.

## Se llena el disco

`docker system df` dice qué ocupa. `docker image prune` borra las imágenes sin nombre y
`docker builder prune`, la caché. Cuidado con `docker system prune -a --volumes`: también se lleva
los datos.

## Error común

Arreglar algo **dentro** del contenedor con `exec`. Al recrearlo se pierde. Úsalo para
averiguar la causa y corrige el Dockerfile.

Sigue con [seguridad](seguridad.md).
