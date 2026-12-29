# Tipos básicos en TypeScript

Los tres tipos más usados son `string`, `number` y `boolean`. Casi nunca hace falta
escribirlos en las variables: TypeScript los deduce.

## Inferencia

```typescript
let nombre = "Ada"; // string
let edad = 36; // number
let activa = true; // boolean

edad = edad + 1;
console.log(nombre, edad, activa); // Ada 37 true

// @ts-expect-error: edad es number desde que se creó
edad = "treinta";
```

Anota cuando el tipo no se pueda deducir:

- los parámetros de las funciones;
- una variable que se declara sin valor;
- un arreglo u objeto que empieza vacío.

```typescript
let mensaje: string;
const pendientes: string[] = [];

mensaje = "Lista vacía";
pendientes.push("leer");
console.log(mensaje, pendientes.length); // Lista vacía 1
```

## null y undefined

Con `strict`, un `string` nunca es `null`. Si puede faltar, el tipo lo dice con `|`:

```typescript
let apodo: string | null = null;
console.log(apodo ?? "sin apodo"); // sin apodo

const usuarios = ["Ada", "Alan"];
const encontrado = usuarios.find((usuario) => usuario === "Grace"); // string | undefined
console.log(encontrado?.length ?? 0); // 0
```

- `a ?? b` usa `b` solo si `a` es `null` o `undefined`.
- `a?.b` devuelve `undefined` en lugar de fallar cuando `a` no existe.

## any y unknown

`any` apaga el comprobador para ese valor. `unknown` también admite cualquier cosa,
pero obliga a comprobar qué es antes de usarlo.

```typescript
const peligroso: any = "texto";
console.log(peligroso.noExiste); // undefined

const seguro: unknown = "texto";
// @ts-expect-error: primero hay que comprobar el tipo
seguro.length;

if (typeof seguro === "string") {
  console.log(seguro.length); // 5
}
```

Usa `unknown` para lo que no conoces y evita `any`: se contagia a todo lo que toca.

## Aserciones

`valor as Tipo` le pide a TypeScript que confíe en ti. No convierte ni comprueba nada.

```typescript
const dato: unknown = "42";

const texto = dato as string; // solo cambia lo que cree el comprobador
const numero = Number(texto); // esto sí convierte

console.log(numero + 1); // 43
```

Si te equivocas, el error aparece al ejecutar. Es mejor comprobar con `typeof`.

## Resumen

| Tipo | Uso |
|---|---|
| `string`, `number`, `boolean` | valores simples |
| `bigint` | enteros más grandes que `Number.MAX_SAFE_INTEGER` |
| `null`, `undefined` | ausencia de valor |
| `unknown` | aún no se sabe qué es |
| `any` | sin comprobación; evítalo |
| `void` | función que no devuelve nada útil |
| `never` | algo que no puede ocurrir |

## Practica

1. Declara `let total = 0` e intenta asignarle `"10"`. Corrígelo con `Number`.
2. Busca un nombre en un arreglo con `find` y muestra su longitud, o `0` si no está.
3. Cambia un `any` por `unknown` y arregla los errores que aparezcan.

Sigue con [arreglos, tuplas y literales](arreglos_tuplas_y_literales.md).
