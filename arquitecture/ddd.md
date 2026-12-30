# Diseño guiado por el dominio (DDD)

DDD propone que el código hable el idioma del negocio y que las reglas vivan en los objetos
a los que pertenecen. Compensa cuando la dificultad está en las **reglas**, no en la técnica.

## Lenguaje ubicuo

La misma palabra en la conversación, en el código y en la base de datos. Si en la clínica
dicen «cita», la clase es `Cita`, no `EventoCalendario`. Cuando el código necesita un
traductor, aparecen los malentendidos.

## Las piezas

| Pieza | Qué es | Ejemplo |
|---|---|---|
| Entidad | tiene identidad; puede cambiar y sigue siendo la misma | un cliente |
| Objeto de valor | se define por su contenido y no cambia | un importe, un correo |
| Agregado | grupo de objetos que se cambia y se guarda junto | pedido con sus líneas |
| Raíz | única puerta de entrada al agregado | el pedido |
| Evento de dominio | algo que ya pasó y le importa al negocio | `PedidoPagado` |
| Servicio de dominio | regla que no pertenece a un solo objeto | calcular un envío |

## Un objeto de valor

```js
class Dinero {
  constructor(centimos, moneda) {
    if (!Number.isInteger(centimos)) throw new Error("Usa céntimos enteros");
    this.centimos = centimos;
    this.moneda = moneda;
    Object.freeze(this);
  }
  sumar(otro) {
    if (otro.moneda !== this.moneda) throw new Error("Monedas distintas");
    return new Dinero(this.centimos + otro.centimos, this.moneda);
  }
}

const total = new Dinero(1050, "EUR").sumar(new Dinero(250, "EUR"));
console.log(total.centimos); // 1300

try {
  total.sumar(new Dinero(100, "USD"));
} catch (error) {
  console.log(error.message); // Monedas distintas
}
```

Con un número suelto, sumar euros y dólares habría pasado desapercibido.

## El agregado protege sus reglas

```js
class Pedido {
  #lineas = [];
  #pagado = false;

  agregar(producto, centimos) {
    if (this.#pagado) throw new Error("Un pedido pagado no se cambia");
    this.#lineas.push({ producto, centimos });
  }
  pagar() {
    if (this.#lineas.length === 0) throw new Error("El pedido está vacío");
    this.#pagado = true;
  }
}

const pedido = new Pedido();
pedido.agregar("Teclado", 4500);
pedido.pagar();
try {
  pedido.agregar("Ratón", 2000);
} catch (error) {
  console.log(error.message); // Un pedido pagado no se cambia
}
```

Nadie puede añadir una línea por detrás: la regla se cumple siempre porque solo hay un camino.

**Reglas de tamaño:** un agregado se guarda en una transacción, así que conviene pequeño.
Entre agregados se guarda el **identificador**, no el objeto.

## Contextos delimitados

«Producto» no significa lo mismo para todos: en el catálogo tiene fotos; en el almacén, peso
y estantería; en facturación, impuestos. En vez de una clase gigante, cada **contexto** tiene
la suya y se comunican por contratos. Estos límites son también la mejor pista para dividir
un [monolito modular](monolito.md) o unos [microservicios](microservicios.md).

## Error común

Llamar DDD a crear carpetas `Entities` y `ValueObjects` con clases que solo tienen datos,
mientras las reglas siguen en los servicios. Eso es un **modelo anémico**. Si solo hay CRUD,
DDD no aporta nada.

Sigue con la [arquitectura hexagonal](hexagonal.md).
