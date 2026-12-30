# Límites, reintentos e idempotencia

## Limitar el uso

Un límite de peticiones (*rate limit*) protege de abusos, de errores en bucle y de facturas
enormes. Al superarlo se responde **429**:

```text
HTTP/1.1 429 Too Many Requests
Retry-After: 30
```

El algoritmo más usado es el **cubo de fichas**: cada petición gasta una ficha y el cubo se
rellena a ritmo constante. Permite una ráfaga corta sin superar la media.

```js
class Cubo {
  constructor(capacidad, porSegundo) {
    Object.assign(this, { capacidad, porSegundo, fichas: capacidad, antes: 0 });
  }
  pedir(ahora) {
    const ganadas = (ahora - this.antes) * this.porSegundo;
    this.fichas = Math.min(this.capacidad, this.fichas + ganadas);
    this.antes = ahora;
    if (this.fichas < 1) return false;
    this.fichas -= 1;
    return true;
  }
}

const cubo = new Cubo(3, 1); // ráfaga de 3, luego 1 por segundo
console.log([0, 0, 0, 0].map((t) => cubo.pedir(t))); // [ true, true, true, false ]
console.log(cubo.pedir(1)); // true
```

Se cuenta por usuario o por clave; por IP solo si no hay otra cosa, porque una oficina entera
puede compartirla. Con varias copias del servidor, el contador va en un sitio común, como
Redis.

## Ser un buen cliente

Ante un 429 o un 503: respeta `Retry-After`; si no viene, espera cada vez el doble con algo de
azar, y ríndete tras unos pocos intentos.

## Repetir sin duplicar

Pagas, se corta la red y no llega la respuesta. ¿Se cobró? `GET`, `PUT` y `DELETE` se pueden
repetir sin efectos nuevos. `POST` no, salvo que el cliente mande una **clave de
idempotencia**:

```js
const respuestas = new Map();
let cobros = 0;

function pagar(clave, importe) {
  const anterior = respuestas.get(clave);
  if (anterior) {
    if (anterior.importe !== importe) return { estado: 422 };
    return anterior.respuesta; // ya se hizo: misma respuesta
  }
  cobros++;
  const respuesta = { estado: 201, id: `pago-${cobros}` };
  respuestas.set(clave, { importe, respuesta });
  return respuesta;
}

const clave = "8f14e45f"; // la genera el cliente, una por intento de compra
console.log(pagar(clave, 50).id); // pago-1
console.log(pagar(clave, 50).id); // pago-1
console.log(cobros); // 1
console.log(pagar(clave, 99).estado); // 422
```

En producción, guardar la clave y hacer el cobro deben ir en la **misma transacción**, con la
clave como columna única: dos peticiones simultáneas no pueden pasar las dos.

## Trabajos largos

Si algo tarda minutos, no mantengas la conexión abierta:

```text
POST /informes          → 202 Accepted   Location: /informes/9
GET  /informes/9        → 200 {"estado": "procesando"}
GET  /informes/9        → 200 {"estado": "listo", "url": "…"}
```

## Error común

Limitar solo el total y olvidar lo delicado: el inicio de sesión necesita un límite propio y
mucho más bajo, contra quien prueba contraseñas.

Sigue con los [webhooks](webhooks.md).
