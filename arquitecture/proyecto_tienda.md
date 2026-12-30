# Proyecto: diseñar una tienda en línea

Un ejercicio completo para usar todo lo anterior. Intenta resolver cada paso en papel antes
de leer la propuesta: no hay una única respuesta correcta.

## El encargo

Una librería quiere vender por internet. Tiene 3000 libros, espera 200 pedidos al día y lo
construirán tres personas en cuatro meses. En Navidad las visitas se multiplican por diez.

## 1. Preguntar antes de dibujar

| Pregunta | Respuesta del cliente |
|---|---|
| ¿Qué pasa si se vende un libro sin existencias? | inaceptable: enfada al comprador |
| ¿Y si las valoraciones tardan un minuto en verse? | sin problema |
| ¿Cuánto puede estar caída la web? | minutos; de noche, algo más |
| ¿Quién guarda los datos de la tarjeta? | nosotros no, una pasarela |

Ya hay dos exigencias distintas: existencias **exactas** y valoraciones que pueden **esperar**.

## 2. Contextos

```text
Catálogo      Ventas              Almacén         Avisos
libro, autor  carrito, pedido     existencias     correos
búsqueda      pago                reservas
```

## 3. La forma del sistema

Tres personas y 200 pedidos al día no justifican microservicios. **Monolito modular**: un
despliegue, una base de datos y un módulo por contexto. Cada módulo solo usa a los demás por
su interfaz pública y no lee sus tablas.

Dentro de Ventas, donde están las reglas, arquitectura **hexagonal**. En Catálogo, que es casi
un CRUD, bastan **capas**. No hace falta la misma receta en todas partes.

## 4. El caso difícil: el último ejemplar

Dos personas compran a la vez el último libro. Leer, comprobar y restar deja un hueco en el
que ambas ven «queda 1». La comprobación y la resta deben ser una sola operación:

```sql
UPDATE existencias
SET disponibles = disponibles - 1
WHERE libro_id = 42 AND disponibles >= 1;
-- 1 fila cambiada: reservado. 0 filas: agotado.
```

La reserva caduca a los 15 minutos si no llega el pago.

## 5. El pago puede fallar a medias

```text
1. Reservar existencias y crear el pedido «pendiente»     (una transacción)
2. Pedir el cobro a la pasarela con el id del pedido      (idempotente)
3. La pasarela avisa por webhook → pedido «pagado»
4. Se publica PedidoPagado → Avisos manda el correo
```

Si el correo falla, la venta sigue siendo válida y se reintenta. Si el aviso de la pasarela
llega dos veces, la segunda no cambia nada.

## 6. Navidad

Lo que crece son las visitas al catálogo, no los pedidos. Caché de páginas y de libros con
unos minutos de vida, la API sin estado con varias copias y las existencias siempre leídas de
la base de datos al comprar.

## 7. Lo que se deja escrito

- Diagramas [C4](diagramas_c4.md) de contexto y contenedores.
- Tres [ADR](decisiones_adr.md): monolito modular, pasarela externa y reserva con caducidad.

## Tu turno

Cambia el encargo y revisa qué decisiones se mantienen:

1. Son 80 desarrolladores en ocho equipos.
2. Se venden también libros digitales, que no se agotan.
3. Abren en cinco países con impuestos y monedas distintas.
4. Cualquiera puede vender sus libros usados.
