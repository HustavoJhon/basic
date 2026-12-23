# Asincronía

JavaScript ejecuta tu código en un solo hilo. Para no quedarse bloqueado esperando
a la red o a un temporizador, deja la tarea pendiente y sigue con lo demás.

```js
console.log("1");
setTimeout(() => console.log("3"), 0);
console.log("2"); // orden: 1, 2, 3
```

## Las tres formas, en orden histórico

### 1. Callbacks

Una función que se ejecutará más tarde. Al encadenar muchas, el código se anida
cada vez más («callback hell»).

### 2. Promesas

Una promesa representa un resultado futuro y tiene tres estados: **pendiente**,
**cumplida** o **rechazada**.

```js
const esperar = (ms, valor) =>
  new Promise((resolver) => setTimeout(() => resolver(valor), ms));

esperar(10, "listo")
  .then((valor) => console.log(valor)) // listo
  .catch((error) => console.log(error.message))
  .finally(() => console.log("fin"));
```

### 3. async/await

Promesas que se leen de arriba abajo. Es la forma más habitual hoy.

```js
const esperar = (ms, valor) =>
  new Promise((resolver) => setTimeout(() => resolver(valor), ms));

async function main() {
  const valor = await esperar(10, "listo");
  console.log(valor); // listo
}
main();
```

## Pedir datos con fetch

```js
async function obtenerUsuario(id) {
  const respuesta = await fetch(`https://jsonplaceholder.typicode.com/users/${id}`);
  if (!respuesta.ok) throw new Error(`HTTP ${respuesta.status}`);
  return respuesta.json();
}
```

`fetch` solo falla por sí mismo si hay un problema de red. Un 404 o un 500 no
lanzan un error: por eso se comprueba `respuesta.ok`.

## Varias tareas a la vez

| Método | Resultado |
|---|---|
| `Promise.all` | Todas; si una falla, falla el conjunto |
| `Promise.allSettled` | Todas, indicando cuál falló |
| `Promise.race` | La primera en terminar, bien o mal |
| `Promise.any` | La primera que termine bien |

```js
Promise.all([Promise.resolve(1), Promise.resolve(2)])
  .then(([a, b]) => console.log(a + b)); // 3
```

## El orden: event loop

1. Primero se ejecuta todo el código síncrono.
2. Después, las promesas pendientes (microtareas).
3. Luego, los temporizadores y eventos (tareas).

```js
setTimeout(() => console.log("temporizador"), 0);
Promise.resolve().then(() => console.log("promesa"));
console.log("síncrono"); // orden: síncrono, promesa, temporizador
```

## Errores comunes

- Olvidar `await`: obtienes una promesa en lugar del valor.
- Usar `await` con `forEach`: no espera. Usa `for...of` o `Promise.all` con `map`.
- Esperar una por una tareas independientes: con `Promise.all` van a la vez.
