# Tipos avanzados en TypeScript

Los tipos se pueden calcular a partir de otros. Se usa sobre todo en librerías; en una
aplicación, lo habitual es aprovechar `keyof`, `typeof` y `satisfies`.

## typeof y keyof

`typeof` obtiene el tipo de un valor y `keyof`, los nombres de sus propiedades. Así hay
una sola fuente: el valor.

```typescript
const colores = { error: "#cc241d", exito: "#98971a" };
type NombreColor = keyof typeof colores; // "error" | "exito"

function color(nombre: NombreColor): string {
  return colores[nombre];
}

console.log(color("error")); // #cc241d
// @ts-expect-error: "aviso" no está en el objeto
color("aviso");
```

## satisfies

Comprueba que un valor cumple un tipo sin olvidar su forma concreta.

```typescript
type Ruta = { url: string; privada?: boolean };

const rutas = {
  inicio: { url: "/" },
  perfil: { url: "/perfil", privada: true },
} satisfies Record<string, Ruta>;

console.log(rutas.perfil.url); // /perfil
// @ts-expect-error: TypeScript recuerda qué rutas existen
const ajustes = rutas.ajustes;
```

Si se anotara `const rutas: Record<string, Ruta>`, cualquier nombre parecería válido.

## Tipos mapeados

Recorren las propiedades de un tipo para crear otro. Así está hecho `Partial`.

```typescript
type Opcional<T> = { [K in keyof T]?: T[K] };
type Errores<T> = { [K in keyof T]?: string };

interface Registro {
  correo: string;
  edad: number;
}

function validar(datos: Opcional<Registro>): Errores<Registro> {
  const errores: Errores<Registro> = {};
  if (!datos.correo?.includes("@")) errores.correo = "Correo no válido";
  if ((datos.edad ?? 0) < 18) errores.edad = "Debe ser mayor de edad";
  return errores;
}

console.log(validar({ correo: "ada", edad: 36 })); // { correo: 'Correo no válido' }
```

Si `Registro` gana un campo, `Errores<Registro>` también.

## Tipos condicionales e infer

`A extends B ? X : Y` elige un tipo según otro. `infer` da nombre a una parte de lo que
encaja.

```typescript
type Elemento<T> = T extends (infer E)[] ? E : T;

const numero: Elemento<number[]> = 5; // number
const texto: Elemento<string> = "hola"; // string

console.log(numero, texto); // 5 hola
```

`ReturnType`, `Parameters` y `Awaited` funcionan así.

## Plantillas de texto

```typescript
type Evento = "click" | "tecla";
type Manejador = `on${Capitalize<Evento>}`; // "onClick" | "onTecla"

const manejadores: Record<Manejador, () => string> = {
  onClick: () => "clic",
  onTecla: () => "tecla",
};

console.log(manejadores.onClick()); // clic
```

## Tipos con marca

Dos `string` son intercambiables aunque signifiquen cosas distintas. Una marca que solo
existe en el tipo evita confundirlos.

```typescript
type UsuarioId = string & { readonly marca: "UsuarioId" };
type PedidoId = string & { readonly marca: "PedidoId" };

const usuarioId = (valor: string) => valor as UsuarioId;
const pedidoId = (valor: string) => valor as PedidoId;

function borrarPedido(id: PedidoId): string {
  return `Pedido ${id} borrado`;
}

console.log(borrarPedido(pedidoId("p-1"))); // Pedido p-1 borrado
// @ts-expect-error: es el identificador de un usuario
borrarPedido(usuarioId("u-1"));
```

## Hasta dónde llegar

Un tipo que nadie entiende cuesta más que el error que evita. Antes de escribir uno
complicado, prueba con una unión, una interfaz más o una utilidad incluida.

## Practica

1. Escribe `SoloLectura<T>` sin usar `Readonly`.
2. Crea un objeto de traducciones y una función que solo acepte sus claves.
3. Escribe un tipo que obtenga lo que hay dentro de una `Promise` y compáralo con `Awaited`.

Repasa la ruta en el [índice de TypeScript](README.md) y construye algo propio: una
lista de tareas en la terminal ya usa uniones, módulos, validación y asincronía.
