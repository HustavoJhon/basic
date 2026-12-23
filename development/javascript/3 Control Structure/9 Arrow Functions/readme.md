# Arrow functions

Una forma más corta de escribir funciones, con una diferencia importante: no
tienen su propio `this`.

## Formas de escribirlas

```js
const sumar = (a, b) => a + b;             // devuelve el resultado
const doble = n => n * 2;                  // un parámetro: paréntesis opcionales
const saludar = () => "Hola";              // sin parámetros: obligatorios
const crear = (nombre) => ({ nombre });    // devolver un objeto: entre paréntesis
const total = (precio, iva) => {           // varias líneas: hace falta return
  const impuesto = precio * iva;
  return precio + impuesto;
};

console.log(sumar(1, 2), doble(4), saludar(), crear("Ada"), total(100, 0.5));
```

## El valor de `this`

Una función normal recibe `this` según **cómo se la llama**. Una arrow usa el del
lugar donde **se escribió**.

```js
const contador = {
  valor: 0,
  sumarTodos(numeros) {
    // La arrow conserva el `this` de sumarTodos.
    numeros.forEach((n) => { this.valor += n; });
    return this.valor;
  },
};
console.log(contador.sumarTodos([1, 2, 3])); // 6
```

## ¿Cuál uso?

| Caso | Función |
|---|---|
| Callbacks (`map`, `filter`, promesas) | Arrow |
| Métodos de un objeto | Método normal |
| Constructores con `new` | `class`; una arrow lanza un error |
| Necesitas `arguments` | Normal, o parámetros rest |

## Error común

`const f = () => { nombre: "Ada" }` devuelve `undefined`: las llaves se leen como
el cuerpo de la función. Escribe `() => ({ nombre: "Ada" })`.

Código de la carpeta: [main.js](main.js).
