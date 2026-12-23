# Parámetros rest y operador spread

Los dos se escriben `...`, pero hacen lo contrario:

- **Rest** junta varios valores en un arreglo.
- **Spread** reparte los elementos de un arreglo u objeto.

## Rest: juntar

```js
function sumar(...numeros) {
  return numeros.reduce((total, n) => total + n, 0);
}
console.log(sumar(1, 2, 3)); // 6

const [primero, ...resto] = [1, 2, 3];
console.log(primero, resto); // 1 [ 2, 3 ]
```

El parámetro rest debe ser el último, y solo puede haber uno.

## Spread: repartir

```js
console.log(Math.max(...[4, 9, 2])); // 9
console.log([...[1, 2], ...[3, 4]]); // [ 1, 2, 3, 4 ]

const base = { tema: "claro", idioma: "es" };
console.log({ ...base, tema: "oscuro" }); // { tema: 'oscuro', idioma: 'es' }
```

En objetos gana la última clave repetida.

## Error común: la copia es superficial

```js
const original = { datos: { valor: 1 } };
const copia = { ...original };
copia.datos.valor = 99;
console.log(original.datos.valor); // 99: comparten el objeto interior

const profunda = structuredClone(original);
profunda.datos.valor = 5;
console.log(original.datos.valor); // 99: ya no se ve afectado
```

Código de la carpeta: [main.js](main.js).
