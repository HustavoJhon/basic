# Acoplamiento y cohesión

Casi todos los consejos de arquitectura se resumen en dos medidas:

- **Acoplamiento:** cuánto hay que saber de una parte para cambiar otra. Interesa **bajo**.
- **Cohesión:** cuánto tienen que ver entre sí las cosas que viven juntas. Interesa **alta**.

La prueba es práctica: si para cambiar una regla de negocio tocas seis archivos de seis
carpetas, hay poca cohesión. Si al tocar uno se rompen otros tres, hay mucho acoplamiento.

## De más a menos acoplado

| Tipo | Ejemplo | Problema |
|---|---|---|
| Por contenido | un módulo cambia las variables internas de otro | cualquier cambio interno rompe a los demás |
| Por datos globales | todos leen y escriben la misma configuración | no se sabe quién la cambió |
| Por control | pasar `esAdmin` para que la función haga otra cosa | quien llama conoce sus ramas |
| Por estructura | recibir un pedido entero para usar solo el total | depende de campos que no usa |
| Por datos | recibir solo lo necesario | el más sano |

## Un ejemplo

```js
// Acoplado: conoce la forma del pedido, del cliente y de su dirección.
function envioAcoplado(pedido) {
  return pedido.cliente.direccion.pais === "ES" ? 5 : 15;
}

// Solo pide lo que necesita.
function envio(pais) {
  return pais === "ES" ? 5 : 15;
}

const pedido = { cliente: { direccion: { pais: "ES" } } };
console.log(envioAcoplado(pedido)); // 5
console.log(envio("FR")); // 15
```

Las dos dan el mismo resultado, pero la segunda se prueba sin fabricar un pedido y sigue
funcionando si mañana la dirección cambia de sitio.

## Cohesión: agrupar por motivo de cambio

```text
Por tipo de archivo          Por función del negocio
controladores/               pedidos/
  pedidos.js                   controlador.js
  pagos.js                     servicio.js
servicios/                     repositorio.js
  pedidos.js                 pagos/
  pagos.js                     controlador.js
```

A la derecha, un cambio en pedidos se queda en una carpeta. En proyectos pequeños da igual;
al crecer, la diferencia se nota mucho.

## El acoplamiento temporal

También hay dependencia cuando dos cosas deben ocurrir **en orden** o **a la vez**. Si al
crear un pedido se llama al servicio de correo y este no responde, ¿falla la compra? Si la
respuesta es sí, las ventas dependen del correo. Los [eventos](eventos.md) rompen esa unión.

## Error común

Buscar acoplamiento cero. Dos partes que colaboran siempre dependen de algo; lo que se
elige es **de qué**. Conviene depender de lo que cambia poco: un contrato pequeño, no los
detalles del otro.

Sigue con los [principios SOLID](solid.md).
