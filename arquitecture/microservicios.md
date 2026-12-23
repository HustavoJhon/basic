# 7. Microservicios

## Qué es

El sistema se divide en servicios pequeños. Cada uno cubre una parte del
negocio, tiene sus propios datos y se despliega sin esperar a los demás.

```text
             ┌──▶ Usuarios ──▶ BD usuarios
Cliente ──▶ API Gateway ──▶ Catálogo ──▶ BD catálogo
             └──▶ Pedidos  ──▶ BD pedidos
```

## Piezas habituales

- **API Gateway:** entrada única que reparte las peticiones.
- **Comunicación síncrona:** HTTP o gRPC, cuando necesitas la respuesta ya.
- **Comunicación asíncrona:** colas o eventos, cuando puede esperar.
- **Observabilidad:** logs centralizados, métricas y trazas entre servicios.

## Ventajas

- Los equipos despliegan a su ritmo.
- Se escala solo el servicio que lo necesita.
- Un fallo puede quedar aislado, si se diseña para ello.

## Inconvenientes

- La red falla, y cada llamada necesita tiempo límite y plan alternativo.
- Los datos entre servicios tardan un poco en coincidir (consistencia eventual).
- Hace falta automatizar despliegues, monitorización y pruebas.

## Problemas típicos y cómo se resuelven

| Problema | Patrón |
|---|---|
| Una operación afecta a varios servicios | **Saga:** pasos con acciones que los compensan |
| Un servicio caído arrastra a los demás | **Circuit breaker:** dejar de llamarlo un rato |
| Un mensaje llega dos veces | **Idempotencia:** repetirlo no cambia el resultado |
| Guardar y publicar un evento sin perder ninguno | **Outbox:** se guardan juntos y se publica después |

## Cuándo usarlos

- **Sí:** varios equipos, partes con cargas muy distintas y buena automatización.
- **No:** un equipo pequeño o un producto cuyo negocio todavía está cambiando.

## Error común

El **monolito distribuido**: servicios que comparten base de datos o que hay que
desplegar juntos. Tiene los costes de ambos modelos y las ventajas de ninguno.

## Cómo llegar desde un monolito

1. Ordena el código como [monolito modular](monolito.md#monolito-modular).
2. Elige un módulo con pocas dependencias y un motivo claro para separarlo.
3. Redirige su tráfico poco a poco al servicio nuevo (patrón *strangler fig*).
4. Evalúa el resultado antes de extraer el siguiente.
