# 10. Arquitectura orientada a eventos

## Qué es

Un componente avisa de que **algo ya ocurrió** («pedido creado») y otros
reaccionan. Quien avisa no sabe quién escucha.

```text
                                ┌──▶ Correo: enviar confirmación
Pedidos ──▶ [pedido creado] ────┼──▶ Almacén: preparar paquete
                broker          └──▶ Analítica: registrar venta
```

## Piezas

- **Productor:** publica el evento.
- **Broker:** lo recibe y lo reparte. RabbitMQ, Kafka, NATS.
- **Consumidor:** reacciona.

## Evento y comando no son lo mismo

| | Evento | Comando |
|---|---|---|
| Significa | Esto ya pasó | Haz esto |
| Ejemplo | `PedidoCreado` | `CrearPedido` |
| Destinatarios | Cero o muchos | Uno |

## Ejemplo dentro de un mismo programa

```js
const { EventEmitter } = require("node:events");

const bus = new EventEmitter();
bus.on("pedido.creado", (p) => console.log(`Correo para ${p.cliente}`));
bus.on("pedido.creado", (p) => console.log(`Preparar pedido ${p.id}`));

bus.emit("pedido.creado", { id: 1, cliente: "Ada" });
```

La idea es idéntica con un broker, solo que los mensajes viajan entre programas.

## Ventajas

- Añadir una reacción nueva no obliga a tocar al productor.
- Un consumidor caído puede ponerse al día si el broker conserva los mensajes.
- Absorbe picos de trabajo.

## Inconvenientes

- Cuesta seguir qué ocurre después de cada evento.
- Los datos no quedan actualizados en todas partes al instante.
- Los mensajes pueden repetirse o llegar desordenados.

## Cuándo usarla

- **Sí:** una acción con muchas reacciones, integraciones, procesos en segundo plano.
- **No:** cuando necesitas la respuesta inmediata para poder continuar.

## Error común

No prepararse para duplicados. Muchos brokers garantizan entregar «al menos una
vez», así que el consumidor debe ser idempotente: por ejemplo, guardar el id del
evento y omitirlo si ya lo procesó.
