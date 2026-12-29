# Genéricos en TypeScript

Un genérico es un tipo con un hueco que se rellena al usarlo. Permite reutilizar código
sin perder la información del tipo.

```typescript
function primero<T>(lista: T[]): T | undefined {
  return lista[0];
}

const numero = primero([10, 20]); // number | undefined
const texto = primero(["a", "b"]); // string | undefined

console.log(numero, texto); // 10 a
```

`T` se deduce del argumento. Con `any` el resultado no tendría tipo; con `T`, sale lo
mismo que entró.

## Restricciones

`extends` exige que el tipo tenga algo.

```typescript
function masLargo<T extends { length: number }>(a: T, b: T): T {
  return a.length >= b.length ? a : b;
}

console.log(masLargo("sol", "luna")); // luna
console.log(masLargo([1, 2, 3], [4])); // [ 1, 2, 3 ]

// @ts-expect-error: un número no tiene length
masLargo(1, 2);
```

## Claves de un objeto

`keyof T` son los nombres de las propiedades de `T`, y `T[K]`, el tipo de una de ellas.

```typescript
function extraer<T, K extends keyof T>(lista: T[], clave: K): T[K][] {
  return lista.map((elemento) => elemento[clave]);
}

const personas = [
  { nombre: "Ada", edad: 36 },
  { nombre: "Alan", edad: 41 },
];

console.log(extraer(personas, "nombre")); // [ 'Ada', 'Alan' ]
console.log(extraer(personas, "edad")); // [ 36, 41 ]

// @ts-expect-error: no existe esa propiedad
extraer(personas, "apellido");
```

## Interfaces y clases genéricas

```typescript
interface Pagina<T> {
  elementos: T[];
  total: number;
}

class Pila<T> {
  #elementos: T[] = [];

  apilar(elemento: T): void {
    this.#elementos.push(elemento);
  }

  sacar(): T | undefined {
    return this.#elementos.pop();
  }
}

const pagina: Pagina<string> = { elementos: ["a", "b"], total: 20 };
console.log(pagina.elementos.length, pagina.total); // 2 20

const pila = new Pila<number>();
pila.apilar(1);
pila.apilar(2);
console.log(pila.sacar()); // 2
```

En `new Pila<number>()` hay que escribir el tipo: empieza vacía y no hay de dónde
deducirlo.

## Tipos de utilidad

Vienen incluidos y crean un tipo a partir de otro. Evitan copiar interfaces casi iguales.

```typescript
interface Usuario {
  id: number;
  nombre: string;
  clave: string;
}

type NuevoUsuario = Omit<Usuario, "id">;
type UsuarioPublico = Pick<Usuario, "id" | "nombre">;

function actualizar(usuario: Usuario, cambios: Partial<NuevoUsuario>): Usuario {
  return { ...usuario, ...cambios };
}

const ada: Usuario = { id: 1, nombre: "Ada", clave: "secreta" };
const cambiada = actualizar(ada, { nombre: "Ada L." });
const publica: UsuarioPublico = { id: cambiada.id, nombre: cambiada.nombre };
console.log(publica); // { id: 1, nombre: 'Ada L.' }
```

| Utilidad | Resultado |
|---|---|
| `Partial<T>` | todo opcional |
| `Required<T>` | todo obligatorio |
| `Readonly<T>` | todo de solo lectura |
| `Pick<T, K>` | solo esas propiedades |
| `Omit<T, K>` | todas menos esas |
| `Record<K, V>` | objeto con claves `K` y valores `V` |
| `ReturnType<F>` | lo que devuelve una función |
| `NonNullable<T>` | sin `null` ni `undefined` |

## Cuándo no usarlos

Un parámetro de tipo que aparece una sola vez no relaciona nada y sobra. `function
imprimir<T>(valor: T): void` se escribe mejor con `valor: unknown`.

## Practica

1. Escribe `ultimo<T>(lista: T[])`.
2. Escribe `agruparPor(lista, clave)` que devuelva un `Map` con las listas de cada grupo.
3. Crea el tipo `Borrador` a partir de un `Articulo`, sin `id` y con todo opcional.

Sigue con [módulos y configuración](modulos_y_configuracion.md).
