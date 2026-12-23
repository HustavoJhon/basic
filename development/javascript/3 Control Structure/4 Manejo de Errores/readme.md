# Manejo de errores

Sirve para que el programa reaccione a un fallo en lugar de detenerse.

## Las cuatro piezas

| Pieza | Qué hace |
|---|---|
| `try` | Contiene el código que puede fallar |
| `catch` | Se ejecuta si algo falló |
| `finally` | Se ejecuta siempre, haya error o no |
| `throw` | Lanza un error propio |

```js
function dividir(a, b) {
  if (b === 0) throw new Error("No se puede dividir entre cero");
  return a / b;
}

try {
  console.log(dividir(10, 0));
} catch (error) {
  console.log(error.message); // No se puede dividir entre cero
} finally {
  console.log("Fin");
}
```

## Tipos de error frecuentes

| Tipo | Ejemplo que lo provoca |
|---|---|
| `SyntaxError` | `JSON.parse("{mal}")` |
| `ReferenceError` | Usar una variable que no existe |
| `TypeError` | `null.nombre` |
| `RangeError` | `new Array(-1)` |

## Error personalizado

```js
class ErrorDeValidacion extends Error {
  constructor(campo, mensaje) {
    super(mensaje);
    this.name = "ErrorDeValidacion";
    this.campo = campo;
  }
}

try {
  throw new ErrorDeValidacion("edad", "Debe ser un número");
} catch (error) {
  if (!(error instanceof ErrorDeValidacion)) throw error;
  console.log(`${error.campo}: ${error.message}`); // edad: Debe ser un número
}
```

## Con código asíncrono

`try/catch` funciona con promesas si usas `await`:

```js
async function cargar() {
  try {
    await Promise.reject(new Error("Sin conexión"));
  } catch (error) {
    console.log(error.message); // Sin conexión
  }
}
cargar();
```

## Errores comunes

- Un `catch` vacío: el fallo queda oculto.
- `throw "texto"`: usa `new Error("texto")` para conservar el rastro.
- No existe captura para un error de sintaxis del propio archivo: ese código no
  llega a ejecutarse.

Código de la carpeta: [main.js](main.js).
