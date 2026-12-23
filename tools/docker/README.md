# Docker

Docker es una plataforma para empaquetar y ejecutar aplicaciones en contenedores. Un contenedor agrupa la aplicación con sus dependencias y se ejecuta de forma aislada en el host.

> Nota: en Linux, Docker se ejecuta de forma nativa. En otros sistemas puede usar una capa de virtualización.

## Conceptos básicos

- **Imagen**: plantilla inmutable (por ejemplo, `nginx:latest`).
- **Contenedor**: instancia en ejecución de una imagen.
- **Dockerfile**: receta para construir una imagen.
- **Volumen**: almacenamiento persistente fuera del ciclo de vida del contenedor.
- **Puerto**: mapeo entre el puerto del host y el del contenedor.

## Comandos frecuentes

```bash
# Ver versión
docker --version

# Listar contenedores
docker ps
docker ps -a

# Listar imágenes
docker images

# Ejecutar un contenedor interactivo
docker run --rm -it ubuntu:24.04 bash

# Ejecutar en segundo plano y publicar un puerto
docker run -d --name web -p 8080:80 nginx:latest

# Ver logs
docker logs -f web

# Detener y eliminar
docker stop web
docker rm web

# Eliminar una imagen
docker rmi nginx:latest
```

## Docker Compose (resumen)

```bash
# Levantar servicios definidos en docker-compose.yml
docker compose up -d

# Ver estado
docker compose ps

# Bajar servicios
docker compose down
```

## Sigue con

- [Dockerfile y Compose](dockerfile_y_compose.md): crear imágenes y unir servicios.
- [Cheat sheet](cheat.md): comandos de consulta rápida.

## Recursos

- [Documentación oficial](https://docs.docker.com/)
- [Referencia de Dockerfile](https://docs.docker.com/reference/dockerfile/)
