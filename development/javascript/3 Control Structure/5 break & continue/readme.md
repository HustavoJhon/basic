# break y continue

| Palabra | Efecto |
|---|---|
| `break` | Sale del ciclo por completo |
| `continue` | Salta a la siguiente vuelta |

```js
for (let i = 1; i <= 5; i++) {
  if (i === 2) continue; // omite el 2
  if (i === 4) break;    // termina antes del 4
  console.log(i);        // 1, 3
}
```

## Etiquetas para ciclos anidados

`break` solo sale del ciclo más interno. Con una etiqueta puede salir de ambos:

```js
buscar: for (const fila of [[1, 2], [3, 4]]) {
  for (const valor of fila) {
    if (valor === 3) {
      console.log("Encontrado");
      break buscar;
    }
  }
}
```

## A tener en cuenta

- No funcionan dentro de `forEach`. Usa `for...of`, o `some`/`find` si buscas algo.
- En un `while`, cuidado con poner `continue` antes de actualizar el contador:
  el ciclo no terminaría nunca.
- En un `switch`, `break` evita que se ejecute también el caso siguiente.

Código de la carpeta: [main.js](main.js).
