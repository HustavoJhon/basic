# Volúmenes y montajes

Lo que se escribe dentro de un contenedor desaparece al borrarlo. Lo que debe durar va fuera.

```bash
docker run --name efimero alpine sh -c 'echo hola > /dato.txt'
docker rm efimero
docker volume create datos
docker run --rm -v datos:/datos alpine sh -c 'echo hola > /datos/dato.txt'
docker run --rm -v datos:/datos alpine cat /datos/dato.txt
```

El segundo contenedor lee lo que escribió el primero, que ya no existe.

## Tres opciones

| Tipo | Ejemplo | Para |
|---|---|---|
| Volumen | `-v datos:/datos` | bases de datos y todo lo que genera la aplicación |
| Carpeta montada | `-v "$PWD":/app` | desarrollo: tu código, visible al instante |
| Memoria | `--tmpfs /tmp` | temporales y secretos que no deben tocar el disco |

Un volumen lo gestiona Docker y no depende de tus carpetas. Un montaje (*bind mount*) expone una
carpeta **tuya**: si el contenedor borra ahí, borra en tu disco.

Con `:ro` al final, el contenedor solo puede leer: `-v "$PWD/nginx.conf":/etc/nginx/nginx.conf:ro`.

## Un detalle que confunde

- Un **volumen vacío** se rellena con lo que la imagen tuviera en esa ruta.
- Una **carpeta montada** la tapa. Si montas tu proyecto en `/app`, el `node_modules` que instaló
  la imagen deja de verse. Se resuelve con un volumen encima: `-v /app/node_modules`.

## Copia de seguridad

Un volumen se copia desde un contenedor auxiliar:

```bash
docker run --rm -v datos:/origen:ro -v "$PWD":/copia alpine tar czf /copia/datos.tar.gz -C /origen .
tar tzf datos.tar.gz
```

Para una base de datos en marcha esto **no vale**: los archivos cambian mientras se copian. Usa su
herramienta, por ejemplo `docker exec bd pg_dump -U postgres tienda > copia.sql`.

## Permisos

Los archivos creados en una carpeta montada pertenecen al usuario del contenedor, a menudo
`root`. En Linux, `--user "$(id -u):$(id -g)"` los crea a tu nombre.

## Ver y borrar

```bash
docker volume ls --filter name=datos
docker volume inspect datos --format '{{.Mountpoint}}'
docker volume rm datos
```

## Errores comunes

- `docker compose down -v` y `docker volume prune` **borran datos** sin papelera.
- Olvidar `-v` con una base de datos y descubrirlo al actualizar la imagen.
- Montar `/var/run/docker.sock`: quien lo controla es administrador de tu equipo.

Sigue con [Dockerfile y Compose](dockerfile_y_compose.md).
