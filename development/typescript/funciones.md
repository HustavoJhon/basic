# Funciones en TypeScript

Los parámetros se anotan siempre. El valor devuelto se deduce, aunque escribirlo en las
funciones públicas evita cambiarlo sin querer.

```typescript
function sumar(a: number, b: number): number {
  return a + b;
}

const doble = (n: number) => n * 2; // devuelve number

console.log(sumar(2, 3), doble(4)); // 5 8

// @ts-expect-error: falta un argumento
sumar(2);
```

## Opcionales, por defecto y rest

```typescript
function saludar(nombre: string, saludo = "Hola", titulo?: string): string {
  const completo = titulo ? `${titulo} ${nombre}` : nombre;
  return `${saludo}, ${completo}`;
}

function total(...precios: number[]): number {
  return precios.reduce((suma, precio) => suma + precio, 0);
}

console.log(saludar("Ada")); // Hola, Ada
console.log(saludar("Ada", "Buenas", "Dra.")); // Buenas, Dra. Ada
console.log(total(10, 20, 5)); // 35
```

Un valor por defecto ya indica el tipo: `saludo` es `string`. Los opcionales van al
final.

## Objeto de opciones

Con más de dos o tres parámetros se lee mejor un objeto: cada valor lleva su nombre y
el orden da igual.

```typescript
interface Opciones {
  pagina?: number;
  limite?: number;
}

function buscar(texto: string, { pagina = 1, limite = 10 }: Opciones = {}): string {
  return `${texto}: página ${pagina}, ${limite} por página`;
}

console.log(buscar("rust")); // rust: página 1, 10 por página
console.log(buscar("rust", { limite: 50 })); // rust: página 1, 50 por página
```

## Funciones como valores

El tipo de una función se escribe `(parámetros) => retorno`.

```typescript
type Operacion = (a: number, b: number) => number;

const operaciones: Record<string, Operacion> = {
  suma: (a, b) => a + b,
  resta: (a, b) => a - b,
};

function aplicar(numeros: number[], cambio: (n: number) => number): number[] {
  return numeros.map((n) => cambio(n));
}

console.log(operaciones["suma"]?.(4, 2)); // 6
console.log(aplicar([1, 2, 3], (n) => n * n)); // [ 1, 4, 9 ]
```

Dentro de `operaciones` no hace falta anotar `a` ni `b`: el tipo sale del contexto.

## void y never

```typescript
function avisar(mensaje: string): void {
  console.log(`Aviso: ${mensaje}`);
}

function fallar(mensaje: string): never {
  throw new Error(mensaje);
}

function leerPuerto(valor: string | undefined): number {
  const texto = valor ?? fallar("Falta el puerto");
  return Number(texto);
}

avisar("empezando"); // Aviso: empezando
console.log(leerPuerto("3000")); // 3000
```

`void` no devuelve nada útil; `never` indica que la función nunca termina de forma
normal, porque siempre lanza un error.

## Sobrecargas

Sirven cuando el tipo devuelto depende del recibido. Se escriben las firmas y después
una sola implementación.

```typescript
function invertir(valor: string): string;
function invertir(valor: number[]): number[];
function invertir(valor: string | number[]): string | number[] {
  return typeof valor === "string"
    ? [...valor].reverse().join("")
    : [...valor].reverse();
}

console.log(invertir("hola").toUpperCase()); // ALOH
console.log(invertir([1, 2, 3])); // [ 3, 2, 1 ]
```

Si basta con una unión o con un [genérico](genericos.md), son más sencillos.

## Practica

1. Escribe `precioFinal(precio, { impuesto, descuento })` con valores por defecto.
2. Escribe `filtrar(lista, condicion)` para textos y pruébala con dos condiciones.
3. Añade `producto` y `division` a `operaciones`.

Sigue con [clases](clases.md).
