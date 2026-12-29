# Puertos, conexiones y `curl`

## Qué está escuchando

```bash
ss -tlnp            # TCP en escucha, con el programa
sudo ss -tulnp      # también UDP y los procesos de otros
ss -tn state established
```

Se lee como `-t` TCP, `-u` UDP, `-l` en escucha, `-n` números y `-p` proceso.

```console
$ ss -tln
State   Recv-Q  Send-Q   Local Address:Port    Peer Address:Port
LISTEN  0       244          127.0.0.1:5432         0.0.0.0:*
LISTEN  0       511            0.0.0.0:80           0.0.0.0:*
```

La dirección importa: `127.0.0.1` solo admite conexiones del propio equipo; `0.0.0.0` y `[::]`, de
cualquiera que llegue por la red.

## ¿Puedo conectar?

```bash
nc -zv servidor 5432
```

| Mensaje | Suele significar |
|---|---|
| `Connection refused` | Se llega, pero nadie escucha en ese puerto |
| `Connection timed out` | Un cortafuegos lo descarta, o no se llega |
| `No route to host` | No hay ruta, o se rechaza expresamente |
| `Name or service not known` | Falla el nombre: DNS |

## `curl`

```console
$ curl -s http://localhost:8000/usuario.json
{"nombre":"Ana","activo":true}
$ curl -s http://localhost:8000/usuario.json | jq -r .nombre
Ana
$ curl -s -o /dev/null -w '%{http_code}\n' http://localhost:8000/nada
404
$ curl -f http://localhost:9999; echo "código $?"
curl: (7) Failed to connect to localhost:9999 after 0 ms: Could not connect to server
código 7
```

| Opción | Efecto |
|---|---|
| `-I` | Solo las cabeceras |
| `-v` | Todo lo que ocurre, también TLS |
| `-L` | Sigue las redirecciones |
| `-o f` / `-O` | Guarda con ese nombre / con el original |
| `-f` | Falla si la respuesta es un error |
| `-s` | Sin barra de progreso |
| `-H 'A: b'` | Añade una cabecera |
| `--json '{…}'` | Envía JSON con POST |
| `--max-time 10` | Se rinde a los 10 segundos |

Por defecto, `curl` termina con 0 aunque reciba un 404: en scripts usa `-f`. Una buena base es
`curl -fsSL`.

## Respuestas HTTP

| Código | Significa |
|---|---|
| 2xx | Bien |
| 3xx | Está en otro sitio |
| 4xx | Error de la petición: 401 sin identificar, 403 prohibido, 404 no existe |
| 5xx | Error del servidor: 502 y 504, no responde el programa que hay detrás |

## Un servidor al momento

`python3 -m http.server 8000 --bind 127.0.0.1` comparte el directorio actual. Sin `--bind`, lo ve
toda la red.

## Mirar el tráfico

```bash
sudo tcpdump -ni any port 5432
```

Sirve para saber si los paquetes llegan. Hazlo solo en redes y equipos que administres.

Sigue con [SSH: trabajar en otro equipo](ssh.md).
