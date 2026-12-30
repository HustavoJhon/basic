# Puertos y redes

Un contenedor tiene su propia red: lo que escucha dentro no se ve desde fuera hasta que
**publicas** el puerto.

```bash
docker run -d --name web -p 127.0.0.1:8080:80 nginx:alpine
curl -s http://localhost:8080 | head -n 4
docker port web
```

`-p FUERA:DENTRO`. Con `127.0.0.1:` delante, solo se entra desde tu equipo.

> **Cuidado:** `-p 5432:5432` abre el puerto a **toda la red**, y Docker escribe sus propias
> reglas, así que cortafuegos como `ufw` no lo tapan. En desarrollo, pon siempre `127.0.0.1:`.

## Contenedores que se hablan

En una red creada por ti, cada contenedor encuentra a los demás **por su nombre**:

```bash
docker network create tienda
docker run -d --name api --network tienda nginx:alpine
docker run --rm --network tienda alpine wget -qO- http://api | head -n 4
```

Entre ellos no hace falta publicar nada: `api` responde en el puerto 80 dentro de `tienda` y
desde fuera no se ve. Es lo que se quiere para una base de datos.

La red `bridge` por defecto **no** resuelve nombres. Por eso siempre se crea una (Compose lo hace
solo).

## localhost no es lo que parece

Dentro de un contenedor, `localhost` es **ese contenedor**:

| Desde | Hacia | Dirección |
|---|---|---|
| tu equipo | un contenedor | `localhost:8080`, el publicado |
| un contenedor | otro de su red | `http://api:80`, nombre y puerto **interno** |
| un contenedor | tu equipo | `host.docker.internal` |

En Linux, para la última hace falta `--add-host=host.docker.internal:host-gateway`.

## La aplicación debe escuchar en 0.0.0.0

Muchos servidores de desarrollo escuchan en `127.0.0.1`, que dentro del contenedor significa
«solo yo». El puerto está publicado, pero la conexión se corta. Se arregla en la aplicación:
`--host 0.0.0.0`.

## Tipos de red

| Tipo | Para |
|---|---|
| `bridge` | lo normal: red privada en una máquina |
| `host` | sin aislamiento de red; el contenedor usa los puertos del equipo |
| `none` | sin red, para procesar algo delicado |
| `overlay` | unir varias máquinas |

## Limpiar

```bash
docker rm -f web api
docker network rm tienda
```

## Error común

Poner `localhost` en la dirección de la base de datos. Funciona en tu equipo y deja de hacerlo al
meter la aplicación en un contenedor. Usa el nombre del servicio, y léelo de una
[variable](configuracion.md).
