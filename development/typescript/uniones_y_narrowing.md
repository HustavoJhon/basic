# Uniones y narrowing en TypeScript

`A | B` significa «uno u otro». Antes de usar algo propio de uno de los dos hay que
comprobar cuál es. Al hacerlo, TypeScript estrecha el tipo: eso es el **narrowing**.

```typescript
function formatear(id: number | string): string {
  if (typeof id === "string") {
    return id.toUpperCase(); // aquí es string
  }
  return id.toFixed(2); // aquí solo puede ser number
}

console.log(formatear("a-7")); // A-7
console.log(formatear(7)); // 7.00
```

## Formas de estrechar

| Comprobación | Para |
|---|---|
| `typeof x === "string"` | primitivos |
| `x instanceof Date` | objetos creados con una clase |
| `"clave" in x` | objetos con formas distintas |
| `Array.isArray(x)` | arreglos |
| `x === null`, `x !== undefined` | valores ausentes |

```typescript
function mostrarFecha(valor: Date | string | null): string {
  if (valor === null) return "sin fecha";
  if (valor instanceof Date) return valor.toISOString().slice(0, 10);
  return valor;
}

console.log(mostrarFecha(null)); // sin fecha
console.log(mostrarFecha(new Date("2026-03-01"))); // 2026-03-01
```

Cuidado con `if (valor)`: también descarta `0` y `""`, que pueden ser datos válidos.

## Uniones discriminadas

El patrón más útil del lenguaje. Cada forma lleva una propiedad con un literal distinto
que dice cuál es.

```typescript
type Figura =
  | { tipo: "circulo"; radio: number }
  | { tipo: "rectangulo"; ancho: number; alto: number };

function area(figura: Figura): number {
  switch (figura.tipo) {
    case "circulo":
      return Math.PI * figura.radio ** 2;
    case "rectangulo":
      return figura.ancho * figura.alto;
  }
}

console.log(area({ tipo: "rectangulo", ancho: 3, alto: 4 })); // 12
console.log(area({ tipo: "circulo", radio: 1 }).toFixed(2)); // 3.14
```

Dentro de cada `case` solo existen las propiedades de esa forma.

## Evitar estados imposibles

Con propiedades opcionales sueltas se pueden escribir combinaciones absurdas, como
«cargando» y «con error» a la vez. Una unión solo permite las que tienen sentido:

```typescript
type Peticion =
  | { estado: "cargando" }
  | { estado: "listo"; datos: string[] }
  | { estado: "fallo"; mensaje: string };

function describir(peticion: Peticion): string {
  switch (peticion.estado) {
    case "cargando":
      return "Cargando…";
    case "listo":
      return `${peticion.datos.length} resultados`;
    case "fallo":
      return `Error: ${peticion.mensaje}`;
    default: {
      const imposible: never = peticion;
      return imposible;
    }
  }
}

console.log(describir({ estado: "listo", datos: ["a", "b"] })); // 2 resultados
console.log(describir({ estado: "fallo", mensaje: "sin red" })); // Error: sin red
```

El `never` del final comprueba que no falta ningún caso: si mañana añades un estado y
olvidas tratarlo, `tsc` lo señala ahí.

## Comprobaciones propias

Una función que devuelve `x is Tipo` enseña a TypeScript a estrechar.

```typescript
interface Gato {
  maullar: () => string;
}

function esGato(valor: unknown): valor is Gato {
  return typeof valor === "object" && valor !== null && "maullar" in valor;
}

const animal: unknown = { maullar: () => "miau" };
if (esGato(animal)) {
  console.log(animal.maullar()); // miau
}
```

TypeScript se fía de lo que devuelvas: si la comprobación está mal, el tipo también.

## Practica

1. Escribe `longitud(x: string | string[])` que funcione con ambos.
2. Añade un `triangulo` a `Figura` y observa dónde se queja `tsc`.
3. Modela un pago que puede ser en efectivo, con tarjeta (últimos 4 dígitos) o por
   transferencia (número de cuenta).

Sigue con [funciones](funciones.md).
