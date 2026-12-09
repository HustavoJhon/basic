# let

Declara una variable con **ámbito de bloque** y permite reasignación.

```js
let nombre = "Ada";
nombre = "Linus"; // ok

if (true) {
  let x = 10;
  console.log(x); // 10
}
// console.log(x); // ReferenceError: x no está definida fuera del bloque
```

A diferencia de `var`, `let` no se redeclara en el mismo ámbito y evita varios errores comunes.
