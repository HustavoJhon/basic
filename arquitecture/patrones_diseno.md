# Patrones de diseño

Soluciones conocidas a problemas que se repiten al organizar clases y objetos.

## ¿Cuántos hay?

El libro clásico *Design Patterns* (1994, la «Gang of Four») describe **23**, en
tres familias:

| Familia | Cantidad | Resuelve | Patrones |
|---|---|---|---|
| **Creacionales** | 5 | Cómo crear objetos | Singleton, Factory Method, Abstract Factory, Builder, Prototype |
| **Estructurales** | 7 | Cómo combinarlos | Adapter, Bridge, Composite, Decorator, Facade, Flyweight, Proxy |
| **De comportamiento** | 11 | Cómo colaboran | Chain of Responsibility, Command, Interpreter, Iterator, Mediator, Memento, Observer, State, Strategy, Template Method, Visitor |

Hay más fuera de ese libro, como Repository o Dependency Injection. No hace falta
memorizarlos todos: estos seis aparecen a menudo.

## 1. Factory: centralizar la creación

```js
function crearAviso(tipo) {
  const avisos = {
    email: { enviar: (t) => `Email: ${t}` },
    sms: { enviar: (t) => `SMS: ${t}` },
  };
  if (!avisos[tipo]) throw new Error(`Tipo desconocido: ${tipo}`);
  return avisos[tipo];
}
console.log(crearAviso("sms").enviar("Hola")); // SMS: Hola
```

## 2. Singleton: una única instancia

Útil para una configuración compartida. Con cuidado: es estado global y complica
las pruebas. En JavaScript un módulo que exporta un objeto ya cumple esa función.

## 3. Adapter: encajar dos interfaces distintas

```js
const pasarelaExterna = { makePayment: (centimos) => `Pagado ${centimos}` };
const pagos = { pagar: (euros) => pasarelaExterna.makePayment(euros * 100) };
console.log(pagos.pagar(5)); // Pagado 500
```

## 4. Decorator: añadir comportamiento sin tocar el original

```js
const sumar = (a, b) => a + b;
const conRegistro = (fn) => (...args) => {
  console.log("Llamada con", args);
  return fn(...args);
};
console.log(conRegistro(sumar)(2, 3)); // 5
```

## 5. Strategy: intercambiar algoritmos

```js
const envios = { normal: () => 5, urgente: (kg) => 10 + kg * 2 };
const coste = (tipo, kg) => envios[tipo](kg);
console.log(coste("urgente", 3)); // 16
```

## 6. Observer: avisar a varios interesados

Un objeto mantiene una lista de suscriptores y los avisa cuando cambia. Es lo que
hace `addEventListener` en el navegador, y la base de los
[eventos](eventos.md).

## ¿Cómo elegir?

1. Escribe primero la solución directa.
2. Identifica qué parte cambia a menudo.
3. Usa un patrón solo si aísla ese cambio.

## Error común

Buscar dónde meter un patrón recién aprendido. Primero va el problema.
