# Objetos literales

ES6 (2015) acortó la forma de escribir objetos con llaves.

| Mejora | Antes | Ahora |
|---|---|---|
| Propiedades | `{ nombre: nombre }` | `{ nombre }` |
| Métodos | `{ ladrar: function () {} }` | `{ ladrar() {} }` |
| Claves calculadas | Se asignaban después | `{ [clave]: valor }` |

```js
const nombre = "Firu";
const campo = "raza";

const perro = {
  nombre,
  [campo]: "Bulldog",
  ladrar() {
    return `${this.nombre} dice guau`;
  },
};

console.log(perro.raza);     // Bulldog
console.log(perro.ladrar()); // Firu dice guau
```

## Error común

Escribir los métodos como arrow function. No tienen `this` propio, así que
`this.nombre` no sería el del objeto. Está explicado en
[Arrow Functions](../9%20Arrow%20Functions/readme.md).

Código de la carpeta: [main.js](main.js).
