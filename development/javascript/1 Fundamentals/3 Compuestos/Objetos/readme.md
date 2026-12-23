# Objetos

Un objeto es una colección de pares clave/valor.

```js
const persona = {
  nombre: "Ada",
  edad: 36,
  activa: true,
};

console.log(persona.nombre); // Ada
persona.edad = 37;           // modificar propiedad
persona.pais = "UK";         // agregar propiedad
```

- Las claves suelen ser strings (o Symbols).
- Los valores pueden ser de cualquier tipo, incluso otros objetos o funciones.

## Acceder a las propiedades

```js
const libro = { titulo: "Dune", autor: { nombre: "Frank" } };
const clave = "titulo";

console.log(libro.titulo);            // Dune
console.log(libro[clave]);            // Dune: la clave está en una variable
console.log(libro.editorial?.nombre); // undefined, sin lanzar un error
console.log("titulo" in libro);       // true
delete libro.titulo;
```

## Recorrer un objeto

```js
const precios = { pan: 1, leche: 2 };
console.log(Object.keys(precios));   // [ 'pan', 'leche' ]
console.log(Object.values(precios)); // [ 1, 2 ]
for (const [producto, precio] of Object.entries(precios)) {
  console.log(producto, precio);
}
```

## Se comparan y se copian por referencia

```js
console.log({ a: 1 } === { a: 1 }); // false: son dos objetos distintos

const original = { a: 1 };
const alias = original;       // el mismo objeto
const copia = { ...original }; // uno nuevo
alias.a = 2;
console.log(original.a, copia.a); // 2 1
```

## `const` no congela el objeto

Impide reasignar la variable, no cambiar sus propiedades. Para bloquear también
las propiedades del primer nivel usa `Object.freeze(objeto)`.

## JSON

```js
const texto = JSON.stringify({ activo: true }); // objeto a texto
console.log(JSON.parse(texto).activo);          // true
```

Código de la carpeta: [main.js](main.js). Continúa con
[programación orientada a objetos](../../../4%20POO/readme.md).
