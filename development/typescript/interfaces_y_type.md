# Interfaces y type en TypeScript

Una interfaz describe la forma de un objeto: qué propiedades tiene y de qué tipo.

```typescript
interface Usuario {
  readonly id: number;
  nombre: string;
  correo?: string;
}

const ada: Usuario = { id: 1, nombre: "Ada" };
ada.nombre = "Ada Lovelace";
console.log(ada.correo ?? "sin correo"); // sin correo

// @ts-expect-error: id es de solo lectura
ada.id = 2;
```

- `correo?` es opcional: puede no estar, así que su tipo incluye `undefined`.
- `readonly` impide cambiarla después de crear el objeto.

## Lo que importa es la forma

No hace falta declarar que un objeto «es» de una interfaz: basta con que encaje.

```typescript
interface ConNombre {
  nombre: string;
}

function presentar(algo: ConNombre): string {
  return `Soy ${algo.nombre}`;
}

const perro = { nombre: "Toby", patas: 4 };
console.log(presentar(perro)); // Soy Toby

// @ts-expect-error: en un objeto escrito ahí mismo, lo que sobra es un error
presentar({ nombre: "Toby", patsa: 4 });
```

La segunda comprobación atrapa erratas en los nombres de las propiedades.

## Anidar y ampliar

```typescript
interface Direccion {
  ciudad: string;
}

interface Persona {
  nombre: string;
  direccion: Direccion;
}

interface Empleado extends Persona {
  puesto: string;
}

const empleado: Empleado = {
  nombre: "Grace",
  direccion: { ciudad: "Lima" },
  puesto: "ingeniera",
};
console.log(empleado.direccion.ciudad); // Lima
```

## type

`type` da nombre a cualquier tipo, no solo a objetos. Con `&` se combinan varios.

```typescript
type Id = number | string;
type Fechas = { creado: Date };
type Articulo = { id: Id; titulo: string } & Fechas;

const articulo: Articulo = {
  id: "a-1",
  titulo: "Tipos",
  creado: new Date("2026-01-15"),
};
console.log(articulo.creado.getUTCFullYear()); // 2026
```

| | `interface` | `type` |
|---|---|---|
| Objetos | sí | sí |
| Uniones, tuplas y primitivos | no | sí |
| Ampliar | `extends` | `&` |
| Declararla dos veces | se fusionan | error |

Una regla sencilla: `interface` para objetos y clases, `type` para lo demás. Lo
importante es usar el mismo criterio en todo el proyecto.

## Métodos y claves libres

```typescript
interface Carrito {
  total(): number;
  vaciar: () => void;
}

interface Traducciones {
  [clave: string]: string;
}

let precios = [10, 5];
const carrito: Carrito = {
  total: () => precios.reduce((suma, precio) => suma + precio, 0),
  vaciar: () => {
    precios = [];
  },
};
console.log(carrito.total()); // 15
carrito.vaciar();
console.log(carrito.total()); // 0

const textos: Traducciones = { hola: "hello", adios: "bye" };
console.log(textos["hola"]); // hello
```

## Practica

1. Define `Producto` con `id`, `nombre`, `precio` y una `descripcion` opcional.
2. Escribe una función que reciba un `Producto` y muestre la descripción o «sin descripción».
3. Crea `ProductoDigital` ampliando `Producto` con `tamanoMb`.

Sigue con [uniones y narrowing](uniones_y_narrowing.md).
