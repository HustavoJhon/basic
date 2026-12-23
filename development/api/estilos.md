# Estilos de API

Los cinco que más vas a encontrar:

| N.º | Estilo | Formato habitual | Fuerte en |
|---|---|---|---|
| 1 | REST | JSON sobre HTTP | APIs públicas y CRUD |
| 2 | GraphQL | JSON, normalmente por un solo endpoint | Pantallas que combinan muchos datos |
| 3 | gRPC | Protocol Buffers sobre HTTP/2 | Comunicación rápida entre servicios |
| 4 | SOAP | XML | Banca, administración y sistemas antiguos |
| 5 | WebSocket | Mensajes en ambos sentidos | Chat, juegos, tiempo real |

## 1. REST

Trabaja con **recursos** identificados por una URL y usa los métodos HTTP.

```http
GET /usuarios/7
```

- **A favor:** sencillo, conocido y aprovecha la caché de HTTP.
- **En contra:** puede traer datos de más, u obligar a hacer varias peticiones.

## 2. GraphQL

El cliente pide exactamente los campos que necesita.

```graphql
query {
  usuario(id: 7) {
    nombre
    pedidos { total }
  }
}
```

- **A favor:** una sola petición a la medida, con un esquema tipado.
- **En contra:** la caché y el control de consultas muy pesadas son más difíciles.

## 3. gRPC

Defines el contrato en un archivo `.proto` y se genera código para cada lenguaje.

```proto
service Usuarios {
  rpc Obtener (UsuarioId) returns (Usuario);
}
```

- **A favor:** mensajes compactos, tipado y streaming.
- **En contra:** no es legible a simple vista y en el navegador necesita un proxy.

## 4. SOAP

Protocolo con reglas estrictas y un contrato WSDL. Es más pesado, pero sigue vivo
en integraciones empresariales.

## 5. WebSocket

Mantiene abierta la conexión, y el servidor puede enviar datos sin que se los
pidan. Si solo necesitas avisos del servidor al cliente, *Server-Sent Events* es
más simple.

## Los webhooks

No son un estilo aparte, sino una API al revés: el otro sistema llama a **tu** URL
cuando ocurre algo, como un pago confirmado. Verifica siempre la firma del mensaje.

## ¿Cuál elijo?

- No lo tienes claro o la API es pública: **REST**.
- Varias aplicaciones con necesidades de datos muy distintas: **GraphQL**.
- Servicios internos con mucho tráfico: **gRPC**.
- Datos en vivo en ambos sentidos: **WebSocket**.
