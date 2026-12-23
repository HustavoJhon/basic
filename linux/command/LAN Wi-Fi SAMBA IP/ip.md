# Tablas IP (cortafuegos)

`iptables` filtra el tráfico de red mediante reglas agrupadas en cadenas.

> **Cuidado:** en un servidor remoto, una regla equivocada puede dejarte sin
> acceso. Permite tu conexión SSH antes de bloquear lo demás.

## Tablas y cadenas

| Tabla | Para qué sirve | Cadenas principales |
|---|---|---|
| `filter` | Permitir o bloquear | `INPUT`, `OUTPUT`, `FORWARD` |
| `nat` | Traducir direcciones | `PREROUTING`, `POSTROUTING`, `OUTPUT` |

- `INPUT`: lo que entra al equipo. `OUTPUT`: lo que sale.
- `FORWARD`: lo que pasa a través de él hacia otra máquina.

## Comandos

| Comando | Descripción |
|---|---|
| `iptables -t filter -L` | Mostrar las cadenas de la tabla de filtro |
| `iptables -t nat -L` | Mostrar las cadenas de la tabla nat |
| `iptables -t filter -F` | Limpiar las reglas de la tabla de filtro |
| `iptables -t nat -F` | Limpiar las reglas de la tabla nat |
| `iptables -t filter -X` | Borrar las cadenas creadas por el usuario |

```bash
# Permitir conexiones telnet entrantes (sin cifrar: usa SSH siempre que puedas)
iptables -t filter -A INPUT -p tcp --dport telnet -j ACCEPT

# Bloquear conexiones HTTP salientes
iptables -t filter -A OUTPUT -p tcp --dport http -j DROP

# Permitir que se reenvíen conexiones POP3
iptables -t filter -A FORWARD -p tcp --dport pop3 -j ACCEPT

# Registrar en el log el tráfico entrante
iptables -t filter -A INPUT -j LOG --log-prefix "DROP INPUT "

# Enmascarar la salida por eth0 (PAT, traducción de puertos)
iptables -t nat -A POSTROUTING -o eth0 -j MASQUERADE

# Redirigir a 10.0.0.2 las conexiones SSH dirigidas a 192.168.0.1
iptables -t nat -A PREROUTING -d 192.168.0.1 -p tcp -m tcp --dport 22 \
  -j DNAT --to-destination 10.0.0.2:22
```

## Cómo se evalúan

Las reglas se leen de arriba abajo y la primera que decide (`ACCEPT`, `DROP`,
`REJECT`) termina el recorrido. Por eso importa el orden. `LOG` solo registra y
sigue adelante.

Las reglas se pierden al reiniciar si no las guardas con el mecanismo de tu
distribución.

## Alternativas actuales

`nftables` es el sucesor de `iptables`. Para un equipo personal, `ufw` es más
sencillo: mira la guía de [hardening](../../security/hardening.md).
