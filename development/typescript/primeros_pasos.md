# Primeros pasos con TypeScript

TypeScript es JavaScript más un comprobador de tipos. Encuentra errores mientras
escribes, como un nombre mal puesto o un dato que puede faltar, y mejora el
autocompletado del editor.

## Crear un proyecto

```bash
mkdir mi-proyecto && cd mi-proyecto
npm init -y
npm install --save-dev typescript @types/node
npx tsc --init          # crea tsconfig.json
```

`@types/node` describe las funciones de Node.js para que el comprobador las conozca.

## El primer programa

```typescript
function saludar(nombre: string): string {
  return `Hola, ${nombre}`;
}

console.log(saludar("Ada")); // Hola, Ada
```

`nombre: string` es una **anotación**: dice qué se acepta. El segundo `: string` indica
lo que devuelve la función.

## Comprobar y ejecutar son dos pasos

| Comando | Qué hace |
|---|---|
| `npx tsc --noEmit` | busca errores de tipos y no genera nada |
| `npx tsc` | comprueba y genera los archivos `.js` |
| `node hola.ts` | ejecuta quitando los tipos, sin comprobarlos |

Node.js ejecuta un archivo aunque tenga errores de tipos. Por eso `tsc --noEmit` se
pasa siempre antes de dar algo por bueno.

## Cómo se ve un error

```typescript
const edad: number = 36;

// @ts-expect-error: un número no tiene toUpperCase
const funcion = edad.toUpperCase;

console.log(funcion); // undefined
```

El mensaje sería `Property 'toUpperCase' does not exist on type 'number'`. En
JavaScript no habría aviso hasta que el programa fallara.

En estos apuntes, `@ts-expect-error` marca una línea que **debe** dar error. Sirve para
los ejemplos; en código real, lo normal es arreglar el error.

## Los tipos desaparecen

Al ejecutar no queda rastro de los tipos. Dos consecuencias importantes:

- No cambian el rendimiento ni el resultado del programa.
- No validan los datos que llegan de fuera: un JSON con otra forma pasa sin aviso. Se
  trata en [errores y validación](errores_y_validacion.md).

## Modo estricto

La opción `strict` de `tsconfig.json` activa las comprobaciones que más errores
evitan, entre ellas avisar de los valores que pueden ser `null` o `undefined`. Déjala
siempre activada.

## Practica

1. Crea el proyecto y ejecuta `saludar` con tu nombre.
2. Llama a `saludar(42)` y lee el error de `tsc`.
3. Ejecuta ese mismo archivo con `node` y observa que funciona igual.

Sigue con [tipos básicos](tipos_basicos.md).
