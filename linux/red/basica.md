# Redes: direcciones, rutas y nombres

Para llegar a una web hacen falta cuatro cosas: una **dirección IP**, una **ruta** de salida, un
**DNS** que traduzca el nombre y un **puerto** abierto en el destino.

## Direcciones

```console
$ ip -br address
lo               UNKNOWN        127.0.0.1/8 ::1/128
wlan0            UP             192.168.1.34/24 fe80::5c2:9aff:fe11:4e2b/64
```

`lo` es el propio equipo (`localhost`). `/24` indica qué parte identifica la red: los tres
primeros números. En `192.168.1.0/24` caben 254 equipos.

| Rango | Uso |
|---|---|
| `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16` | Redes privadas |
| `127.0.0.0/8` | El propio equipo |
| `169.254.0.0/16` | No se consiguió dirección: suele fallar DHCP |

El *router* reparte las direcciones con **DHCP** y traduce las privadas a una pública con **NAT**.

## Rutas

```console
$ ip route
default via 192.168.1.1 dev wlan0 proto dhcp metric 600
192.168.1.0/24 dev wlan0 proto kernel scope link src 192.168.1.34 metric 600
```

`default` es la salida para todo lo que no está en la red local: la **puerta de enlace**.

## Nombres

`/etc/hosts` se consulta normalmente antes que el DNS:

```console
$ getent hosts localhost
::1             localhost
$ cat /etc/hosts
127.0.0.1 localhost
::1 localhost
127.0.1.1 equipo
```

```bash
getent hosts example.com     # como lo resuelve tu equipo
dig +short example.com       # pregunta directa al DNS
dig @1.1.1.1 example.com     # a otro servidor
resolvectl status            # qué DNS usas, con systemd-resolved
```

| Registro | Da |
|---|---|
| `A` / `AAAA` | IPv4 / IPv6 |
| `CNAME` | Otro nombre |
| `MX` | Servidor de correo |
| `TXT` | Texto, para verificaciones |

Un cambio de DNS tarda en verse lo que diga su TTL.

## Puertos

Una IP identifica el equipo y el **puerto**, el programa: 22 SSH, 53 DNS, 80 HTTP, 443 HTTPS, 5432
PostgreSQL.

**TCP** confirma cada dato; **UDP** no, pero es más ágil: vídeo, juegos, DNS.

## No hay Internet: de abajo arriba

```bash
ip -br link               # 1. ¿la interfaz está UP?
ip -br address            # 2. ¿tengo IP?
ping -c 3 192.168.1.1     # 3. ¿llego al router?
ping -c 3 1.1.1.1         # 4. ¿llego a Internet?
getent hosts example.com  # 5. ¿funciona el DNS?
curl -I https://example.com   # 6. ¿responde la web?
```

El primer paso que falla señala el problema. Si 4 funciona y 5 no, es el DNS. Ten en cuenta que
algunos equipos no responden a `ping` aunque estén bien.

`tracepath example.com` muestra por dónde se pasa y dónde se corta.

Sigue con [Puertos, conexiones y `curl`](conexiones.md).
