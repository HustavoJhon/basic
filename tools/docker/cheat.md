# Docker Cheat Sheet

## Docker Basic

**Check Docker version.**
`docker --version or docker -v`

**Display system-wide information about Docker.**
`docker info`

**Download an image from Docker Hub.**
`docker pull <image_name>`

**List local Docker images.**
`docker images or docker image ls`

**List running containers.**
`docker ps or docker container ls`

**List all containers (including stopped ones)**
`docker ps -a or docker container ls -a`

**Create and start a new container from an image.**
`docker run <option> <image_name>`

## Container Lifecycle

**Start a stopped container.**
`docker start <container_name/id>`

**Stop a running container gracefully.**
`docker stop <container_name/id>`

**Restart a container.**
`docker restart <container_name/id>`

**Remove a stopped container.**
`docker rm <container_name/id>`

## Inspect and Debug

**Follow the logs of a container.**
`docker logs -f <container_name/id>`

**Open a shell inside a running container.**
`docker exec -it <container_name/id> sh`

**Show live resource usage.**
`docker stats`

**Show low-level details.**
`docker inspect <container_name/id>`

## Volumes, Networks and Clean Up

**List volumes and networks.**
`docker volume ls and docker network ls`

**Show the disk space used by Docker.**
`docker system df`

**Remove stopped containers, unused networks and dangling images.**
`docker system prune`
