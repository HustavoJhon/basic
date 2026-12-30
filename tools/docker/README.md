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

## Orden de lectura

### Uso diario

1. [Comandos frecuentes](cheat.md): crear, inspeccionar y limpiar contenedores.
2. [Datos que sobreviven](volumenes.md): volúmenes y montajes.
3. [Puertos y redes](redes.md): publicar un servicio y unir contenedores por su nombre.
4. [Encontrar fallos](depurar.md): por qué se cierra, no responde o llena el disco.

### Construir imágenes

5. [Dockerfile](dockerfile_y_compose.md): describir una imagen paso a paso.
6. [Imágenes pequeñas y rápidas](optimizar_imagenes.md): aprovechar la caché y dejar fuera lo que sobra.

### Docker Compose

7. [Varios servicios con Compose](compose.md): levantar aplicación y base de datos juntas.
8. [Configuración y secretos](configuracion.md): la misma imagen en todas partes, con datos distintos.

### Producción

9. [Seguridad y límites](seguridad.md): usuario sin privilegios, recursos y análisis de imágenes.
10. [Publicar imágenes](registros.md): etiquetas, registros y varias arquitecturas.
11. [Orquestación](orquestacion.md): muchos contenedores en varios servidores.

### Proyectos integradores

12. [Una API con su base de datos](proyecto.md): imagen, salud, secretos y datos que sobreviven.

## Recursos

- [Documentación oficial](https://docs.docker.com/)
- [Referencia de Dockerfile](https://docs.docker.com/reference/dockerfile/)
