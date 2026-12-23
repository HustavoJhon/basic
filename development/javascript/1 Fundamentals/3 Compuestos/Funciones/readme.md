# Funciones

> Una funcion es un bloque de código autocontenido, que se puede definir una vez y ejecutar en cualquier momento, Opcionalmente, una funcion puede aceptar parametros y devolver un valor.

>Las funciones de Javascript son objetos, un tipo especial de objeto.

>Se dice que las funciones son ciudadanos de primera clase porque pueden asignarse a un valor, y pueden pasarse como argumentos y usarse como un valor de retorno


### ***Funciones Declaradas***

```js
function estoEsUnaFuncion(){
    console.log("Uno");
    console.log("Dos");
    console.log("Tres");
}
```

## Tres formas de crear una función

| N.º | Forma | ¿Se puede llamar antes de definirla? |
|---|---|---|
| 1 | Declarada: `function sumar() {}` | Sí (hoisting) |
| 2 | Expresada: `const sumar = function () {}` | No |
| 3 | Arrow: `const sumar = () => {}` | No |

```js
console.log(sumar(2, 3)); // 5: la declaración se eleva
function sumar(a, b) {
  return a + b;
}

const restar = function (a, b) {
  return a - b;
};
const multiplicar = (a, b) => a * b;
console.log(restar(5, 2), multiplicar(2, 4)); // 3 8
```

## Parámetros y retorno

- **Parámetro:** el nombre en la definición. **Argumento:** el valor que envías.
- Sin `return`, la función devuelve `undefined`.

```js
function saludar(nombre = "mundo") {
  return `Hola, ${nombre}`;
}
console.log(saludar(), saludar("Ada")); // Hola, mundo Hola, Ada
```

## Scope y closures

Una función puede usar las variables del lugar donde se creó, incluso cuando ese
lugar ya terminó. Eso es un **closure**:

```js
function crearContador() {
  let cuenta = 0;
  return () => ++cuenta;
}
const siguiente = crearContador();
siguiente();
console.log(siguiente()); // 2
```

## Recursividad

Una función que se llama a sí misma. Necesita un **caso base** que la detenga.

```js
const factorial = (n) => (n <= 1 ? 1 : n * factorial(n - 1));
console.log(factorial(5)); // 120
```

## Ejemplos de la carpeta

[introduccion.js](introduccion.js), [argument.js](argument.js),
[scoope.js](scoope.js), [hoisting.js](hoisting.js),
[recursivas.js](recursivas.js) y [predefinidas.js](predefinidas.js).
