# Destructuración

Extrae valores de arreglos y objetos en variables, en una sola línea.

## 1. Arreglos: cuenta la posición

```js
const [primero, , tercero] = ["a", "b", "c"];
console.log(primero, tercero); // a c

let x = 1, y = 2;
[x, y] = [y, x]; // intercambiar
console.log(x, y); // 2 1
```

## 2. Objetos: cuenta el nombre

```js
const persona = { nombre: "Ada", edad: 36 };
const { edad, nombre } = persona; // el orden da igual
console.log(nombre, edad); // Ada 36
```

## 3. Renombrar y valores por defecto

```js
const { nombre: alias, pais = "Perú" } = { nombre: "Ada" };
console.log(alias, pais); // Ada Perú
```

El valor por defecto solo se aplica con `undefined`, no con `null`.

## 4. Objetos anidados

```js
const usuario = { direccion: { ciudad: "Lima" } };
const { direccion: { ciudad } } = usuario;
console.log(ciudad); // Lima
```

## 5. En los parámetros

```js
function saludar({ nombre, saludo = "Hola" }) {
  return `${saludo}, ${nombre}`;
}
console.log(saludar({ nombre: "Ada" })); // Hola, Ada
```

## Error común

Destructurar `null` o `undefined` lanza un `TypeError`. Protege el valor:
`const { nombre } = datos ?? {};`

Código de la carpeta: [main.js](main.js). Su comentario dice que hay que respetar
el orden: eso vale para arreglos; en objetos solo importa el nombre.
