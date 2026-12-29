# Asincronía en TypeScript

Una función `async` devuelve siempre una promesa, y su tipo indica qué habrá dentro:
`Promise<string>` acabará siendo un `string`.

```typescript
const esperar = (ms: number) =>
  new Promise<void>((resolver) => setTimeout(resolver, ms));

async function saludar(nombre: string): Promise<string> {
  await esperar(10);
  return `Hola, ${nombre}`;
}

console.log(await saludar("Ada")); // Hola, Ada
```

`await` se puede usar fuera de una función si el archivo es un módulo.

## Olvidar el await

```typescript
async function contar(): Promise<number> {
  return 3;
}

const total = contar();
// @ts-expect-error: total es Promise<number>, no number
console.log(total + 1);

console.log((await total) + 1); // 4
```

Si no usas el resultado, `tsc` no avisa. La regla `no-floating-promises` de
[typescript-eslint](https://typescript-eslint.io) cubre ese hueco.

## Pedir datos

`respuesta.json()` devuelve `any`. Guárdalo como `unknown` y valídalo, como en
[errores y validación](errores_y_validacion.md).

```typescript
interface Tarea {
  id: number;
  titulo: string;
}

function esTarea(dato: unknown): dato is Tarea {
  return (
    typeof dato === "object" &&
    dato !== null &&
    "id" in dato &&
    typeof dato.id === "number" &&
    "titulo" in dato &&
    typeof dato.titulo === "string"
  );
}

async function leerTarea(url: string): Promise<Tarea> {
  const respuesta = await fetch(url, { signal: AbortSignal.timeout(5000) });
  if (!respuesta.ok) throw new Error(`HTTP ${respuesta.status}`);
  const dato: unknown = await respuesta.json();
  if (!esTarea(dato)) throw new TypeError("Respuesta inesperada");
  return dato;
}

// Una URL con los datos dentro, para probar sin servidor
const url = 'data:application/json,{"id":1,"titulo":"Leer"}';
console.log((await leerTarea(url)).titulo); // Leer
```

Tres detalles que se olvidan: `fetch` no falla con un 404 (hay que mirar `ok`), no tiene
un límite de tiempo corto y la respuesta puede no ser la esperada.

## Varias a la vez

Dos `await` seguidos suman sus esperas. `Promise.all` las hace coincidir y conserva el
tipo de cada una.

```typescript
const responder = <T>(valor: T, ms: number) =>
  new Promise<T>((resolver) => setTimeout(() => resolver(valor), ms));

const [nombre, edad] = await Promise.all([
  responder("Ada", 20), // string
  responder(36, 10), // number
]);

console.log(nombre.toUpperCase(), edad + 1); // ADA 37
```

Si una falla, `Promise.all` falla entera. `Promise.allSettled` espera a todas y dice
cómo terminó cada una:

```typescript
const resultados = await Promise.allSettled([
  Promise.resolve("bien"),
  Promise.reject(new Error("sin red")),
]);

for (const resultado of resultados) {
  if (resultado.status === "fulfilled") {
    console.log(resultado.value); // bien
  } else {
    console.log(String(resultado.reason)); // Error: sin red
  }
}
```

Es una unión discriminada: `value` solo existe si se cumplió.

| Función | Termina cuando |
|---|---|
| `Promise.all` | se cumplen todas o falla una |
| `Promise.allSettled` | terminan todas |
| `Promise.race` | termina la primera, bien o mal |
| `Promise.any` | se cumple la primera |

## Practica

1. Escribe `conReintentos(accion, veces)` que repita una función `async` si falla.
2. Pide tres tareas a la vez y muestra solo las que llegaron bien.
3. Quita un `await` de tu código y busca qué línea señala `tsc`.

Sigue con [tipos avanzados](tipos_avanzados.md).
