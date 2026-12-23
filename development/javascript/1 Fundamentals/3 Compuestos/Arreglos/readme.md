<h1 align="center"> Arreglos - arrays </h1>

Los arrays (Arrays o matrices) son objetos de tipo lista cuyo prototipo tiene metodos para realizar operaciones de recorrido y mutacion.

Ni la longitud o los tipos de los elementos del array son fijos.

Dado que la longitud de un array puede cambiar en cualquier momento, y los datos pueden almacenarse en ubicaciones no contiguas en el, no se garantiza que los arrays JavaScript sean densos, esto depende de como el programador opte por usarlos.

```js
// estas son las diferentes maneras de crear un Arreglo
    var bebidas = ["Coffee", "Tea", "Lemonade"];
    var bebidas = new Array("Coffee", "Tea", "Lemonade");
```

## Acceder y modificar

Los índices empiezan en 0.

```js
const frutas = ["pera", "uva", "kiwi"];
console.log(frutas[0], frutas.length); // pera 3
console.log(frutas.at(-1));            // kiwi
```

## Métodos principales

| Objetivo | Método | ¿Modifica el original? |
|---|---|---|
| Añadir o quitar al final | `push`, `pop` | Sí |
| Añadir o quitar al inicio | `unshift`, `shift` | Sí |
| Insertar o borrar en medio | `splice` | Sí |
| Ordenar | `sort` | Sí (`toSorted` no) |
| Copiar un trozo | `slice` | No |
| Transformar cada elemento | `map` | No |
| Quedarse con algunos | `filter` | No |
| Encontrar uno | `find`, `findIndex` | No |
| Reducir a un valor | `reduce` | No |
| Comprobar | `includes`, `some`, `every` | No |

```js
const notas = [12, 18, 9];
console.log(notas.map((n) => n + 1));                 // [ 13, 19, 10 ]
console.log(notas.filter((n) => n >= 11));            // [ 12, 18 ]
console.log(notas.find((n) => n > 15));               // 18
console.log(notas.reduce((suma, n) => suma + n, 0));  // 39
```

## Errores comunes

```js
console.log([10, 9, 1].sort());                // [ 1, 10, 9 ]: ordena como texto
console.log([10, 9, 1].sort((a, b) => a - b)); // [ 1, 9, 10 ]

const a = [1];
const b = a;      // no es una copia, es el mismo arreglo
b.push(2);
console.log(a);   // [ 1, 2 ]
const copia = [...a]; // esto sí es una copia
```

Código de la carpeta: [arrays.js](arrays.js) y [metodos.js](metodos.js).
