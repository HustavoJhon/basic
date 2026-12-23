# Ciclos

Un ciclo repite un bloque de código. JavaScript tiene **cinco**:

| N.º | Ciclo | Úsalo cuando |
|---|---|---|
| 1 | `for` | Sabes cuántas veces repetir o necesitas el índice |
| 2 | `while` | Repites mientras se cumpla una condición |
| 3 | `do...while` | Debe ejecutarse al menos una vez |
| 4 | `for...of` | Recorres los **valores** de un arreglo o string |
| 5 | `for...in` | Recorres las **claves** de un objeto |

## 1. for

```js
for (let i = 1; i <= 3; i++) {
  console.log(i); // 1, 2, 3
}
```

Sus tres partes son: inicio, condición y lo que ocurre tras cada vuelta.

## 2. while

```js
let intentos = 0;
while (intentos < 3) {
  intentos++;
}
console.log(intentos); // 3
```

## 3. do...while

```js
let numero = 10;
do {
  console.log(numero); // 10: se ejecuta aunque la condición sea falsa
} while (numero < 5);
```

## 4. for...of

```js
for (const fruta of ["pera", "uva"]) {
  console.log(fruta); // pera, uva
}
```

## 5. for...in

```js
const persona = { nombre: "Ada", edad: 36 };
for (const clave in persona) {
  console.log(`${clave}: ${persona[clave]}`);
}
```

## Alternativas con arreglos

```js
const precios = [10, 20, 30];
console.log(precios.map((p) => p * 2));              // [ 20, 40, 60 ]
console.log(precios.filter((p) => p > 10));          // [ 20, 30 ]
console.log(precios.reduce((total, p) => total + p, 0)); // 60
```

## Errores comunes

- **Ciclo infinito:** olvidar cambiar la variable de la condición.
- **Pasarse por uno:** usar `i <= lista.length` en vez de `i < lista.length`.
- **`for...in` en arreglos:** da los índices como strings; usa `for...of`.

## Practica

1. Imprime del 10 al 1.
2. Suma los números pares del 1 al 100. Resultado: 2550.
3. Cuenta las vocales de una palabra.

Código de la carpeta: [ciclos.js](ciclos.js), [main.js](main.js) y
[ejemplos.js](ejemplos.js).
