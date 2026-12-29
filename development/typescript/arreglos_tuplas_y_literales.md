# Arreglos, tuplas y literales en TypeScript

## Arreglos

`string[]` es un arreglo de textos. `Array<string>` significa lo mismo.

```typescript
const notas: number[] = [7, 9, 5];
notas.push(10);

const aprobadas = notas.filter((nota) => nota >= 6); // number[]
const textos = aprobadas.map((nota) => `Nota: ${nota}`); // string[]

console.log(aprobadas); // [ 7, 9, 10 ]
console.log(textos[0]); // Nota: 7

// @ts-expect-error: solo admite números
notas.push("ocho");
```

El tipo pasa por `filter` y `map` sin que haya que anotarlo.

## Una posición puede no existir

```typescript
const colores = ["rojo", "verde"];
const quinto = colores[4];
console.log(quinto); // undefined
```

Por defecto TypeScript cree que `quinto` es `string`. La opción
`noUncheckedIndexedAccess` de `tsconfig.json` lo convierte en `string | undefined` y
obliga a comprobarlo.

## Solo lectura

```typescript
const dias: readonly string[] = ["lunes", "martes"];

// @ts-expect-error: push no existe en un arreglo de solo lectura
const agregar = dias.push;

console.log([...dias, "miércoles"].length); // 3
```

`const` impide reasignar la variable; `readonly` impide modificar el contenido.

## Tuplas

Un arreglo de tamaño fijo en el que cada posición tiene su tipo.

```typescript
const punto: [number, number] = [10, 20];
const [x, y] = punto;
console.log(x + y); // 30

type Entrada = [clave: string, valor: number];
const entrada: Entrada = ["edad", 36];
console.log(entrada[0]); // edad
```

Con más de dos o tres datos es más claro un objeto con nombres.

## Tipos literales

Un tipo puede ser un valor concreto. Al unir varios se consigue una lista cerrada de
opciones, con autocompletado.

```typescript
type Talla = "S" | "M" | "L";

let talla: Talla = "M";
console.log(talla); // M

// @ts-expect-error: "XXL" no es una opción
talla = "XXL";
```

## as const

Congela un valor: sus propiedades son de solo lectura y sus tipos, literales. Permite
tener una lista para recorrer y sacar de ella el tipo, sin escribirla dos veces.

```typescript
const ROLES = ["lector", "editor", "admin"] as const;
type Rol = (typeof ROLES)[number]; // "lector" | "editor" | "admin"

const rol: Rol = "editor";
console.log(ROLES.includes(rol)); // true
```

TypeScript también tiene `enum`, pero genera código propio y Node.js no lo ejecuta
directamente. Una unión de literales cubre casi todos los casos.

## Record y Map

```typescript
const precios: Record<string, number> = { pan: 2, leche: 3 };
precios["queso"] = 8;
console.log(Object.keys(precios).length); // 3

const visitas = new Map<string, number>();
visitas.set("inicio", (visitas.get("inicio") ?? 0) + 1);
console.log(visitas.get("inicio")); // 1
```

`Map` avisa de que `get` puede devolver `undefined`; por eso hace falta el `?? 0`.

## Practica

1. Crea un arreglo de precios y calcula el total con `reduce`.
2. Define un tipo `Dia` con los días laborables e intenta asignarle `"domingo"`.
3. Cuenta cuántas veces aparece cada letra de una palabra con un `Map<string, number>`.

Sigue con [interfaces y type](interfaces_y_type.md).
