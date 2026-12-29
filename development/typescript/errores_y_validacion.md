# Errores y validación en TypeScript

## Lo capturado es unknown

En JavaScript se puede lanzar cualquier cosa, así que en el `catch` hay que comprobar
qué ha llegado.

```typescript
function leerConfiguracion(texto: string): unknown {
  try {
    return JSON.parse(texto);
  } catch (error) {
    if (error instanceof SyntaxError) {
      console.log("El JSON no es válido"); // El JSON no es válido
      return {};
    }
    throw error;
  }
}

console.log(leerConfiguracion("{mal")); // {}
```

Se trata lo que se espera y se relanza el resto. Un `catch` vacío esconde los fallos.

## Errores propios

```typescript
class SaldoInsuficiente extends Error {
  readonly faltan: number;

  constructor(faltan: number, opciones?: ErrorOptions) {
    super(`Faltan ${faltan}`, opciones);
    this.name = "SaldoInsuficiente";
    this.faltan = faltan;
  }
}

function pagar(saldo: number, precio: number): number {
  if (precio > saldo) throw new SaldoInsuficiente(precio - saldo);
  return saldo - precio;
}

try {
  pagar(10, 25);
} catch (error) {
  if (error instanceof SaldoInsuficiente) console.log(error.faltan); // 15
}
```

Al envolver otro error, pásalo como `{ cause: error }` para no perder el original.

## El error como valor

La firma de una función no dice qué errores lanza. Si el fallo es algo normal, como un
formulario mal rellenado, devolverlo obliga a tratarlo.

```typescript
type Result<T> = { ok: true; valor: T } | { ok: false; error: string };

function leerEdad(texto: string): Result<number> {
  const edad = Number(texto);
  if (texto.trim() === "" || !Number.isInteger(edad)) {
    return { ok: false, error: "No es un número entero" };
  }
  if (edad < 0 || edad > 130) return { ok: false, error: "Fuera de rango" };
  return { ok: true, valor: edad };
}

for (const texto of ["36", "abc", "200"]) {
  const resultado = leerEdad(texto);
  console.log(resultado.ok ? resultado.valor : resultado.error);
}
// 36
// No es un número entero
// Fuera de rango
```

Hasta comprobar `ok` no se puede leer `valor`.

## Validar lo que viene de fuera

Los tipos no existen al ejecutar. Este código compila y está mal:

```typescript
interface Usuario {
  nombre: string;
  edad: number;
}

const usuario = JSON.parse('{"nombre": "Ada"}') as Usuario;
console.log(usuario.edad); // undefined
```

`as` ha mentido: `edad` debería ser un número. Lo que llega de una API, un archivo o un
formulario se recibe como `unknown` y se comprueba en la entrada:

```typescript
interface Usuario {
  nombre: string;
  edad: number;
}

function esUsuario(dato: unknown): dato is Usuario {
  return (
    typeof dato === "object" &&
    dato !== null &&
    "nombre" in dato &&
    typeof dato.nombre === "string" &&
    "edad" in dato &&
    typeof dato.edad === "number"
  );
}

function leerUsuario(json: string): Usuario {
  const dato: unknown = JSON.parse(json);
  if (!esUsuario(dato)) throw new TypeError("Usuario no válido");
  return dato;
}

console.log(leerUsuario('{"nombre": "Ada", "edad": 36}').edad); // 36
```

Pasada la entrada, el resto del programa ya puede confiar en el tipo. Con muchas formas
distintas conviene una librería como [Zod](https://zod.dev), que genera el tipo y la
comprobación a partir de una sola definición.

## Practica

1. Escribe `dividir(a, b)` que devuelva un `Result<number>`.
2. Añade `correo` opcional a `Usuario` y a `esUsuario`.
3. Escribe `leerUsuarios(json)` para un arreglo, con `Array.isArray` y `every`.

Sigue con [asincronía](asincronia.md).
