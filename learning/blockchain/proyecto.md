# Proyecto: tu propia blockchain

Junta lo aprendido en un programa de unas cien líneas, sin dependencias: firmas, bloques enlazados,
prueba de trabajo, saldos y la regla de la cadena con más trabajo.

Guárdalo como `cadena.mjs` y ejecútalo con `node cadena.mjs`.

```js
import { createHash, generateKeyPairSync, createPublicKey, sign, verify } from "node:crypto";

const hash = (texto) => createHash("sha256").update(texto).digest("hex");
const DIFICULTAD = 3;
const PREMIO = 50;

class Cartera {
  constructor() {
    const { privateKey, publicKey } = generateKeyPairSync("ec", { namedCurve: "secp256k1" });
    this.privada = privateKey;
    this.direccion = publicKey.export({ type: "spki", format: "der" }).toString("hex");
  }
  pagar(a, cantidad, nonce) {
    const tx = { de: this.direccion, a, cantidad, nonce };
    return { ...tx, firma: sign("sha256", contenido(tx), this.privada).toString("hex") };
  }
}

const contenido = ({ de, a, cantidad, nonce }) =>
  Buffer.from(JSON.stringify([de, a, cantidad, nonce]));

function firmaValida(tx) {
  const clave = createPublicKey({ key: Buffer.from(tx.de, "hex"), type: "spki", format: "der" });
  return verify("sha256", contenido(tx), clave, Buffer.from(tx.firma, "hex"));
}

const hashDe = ({ anterior, transacciones, nonce }) =>
  hash(JSON.stringify([anterior, transacciones, nonce]));

const GENESIS = { anterior: "0", transacciones: [], nonce: 0 };

class Cadena {
  bloques = [GENESIS];

  // Recorre toda la historia: devuelve los saldos o explica qué falla.
  static revisar(bloques) {
    if (hashDe(bloques[0]) !== hashDe(GENESIS)) throw new Error("otro origen");
    const saldos = new Map();
    const nonces = new Map();
    const sumar = (quien, n) => saldos.set(quien, (saldos.get(quien) ?? 0) + n);
    for (let i = 1; i < bloques.length; i++) {
      const bloque = bloques[i];
      if (bloque.anterior !== hashDe(bloques[i - 1])) throw new Error(`bloque ${i} mal enlazado`);
      if (!hashDe(bloque).startsWith("0".repeat(DIFICULTAD))) throw new Error("falta trabajo");
      const [premio, ...pagos] = bloque.transacciones;
      if (premio.de !== null || premio.cantidad !== PREMIO) throw new Error("premio falso");
      sumar(premio.a, PREMIO);
      for (const tx of pagos) {
        if (!Number.isInteger(tx.cantidad) || tx.cantidad <= 0) throw new Error("cantidad mala");
        if (!firmaValida(tx)) throw new Error("firma falsa");
        if (tx.nonce !== (nonces.get(tx.de) ?? 0)) throw new Error("transacción repetida");
        if ((saldos.get(tx.de) ?? 0) < tx.cantidad) throw new Error("sin saldo");
        nonces.set(tx.de, tx.nonce + 1);
        sumar(tx.de, -tx.cantidad);
        sumar(tx.a, tx.cantidad);
      }
    }
    return saldos;
  }

  minar(minero, pagos = []) {
    const premio = { de: null, a: minero, cantidad: PREMIO };
    const bloque = {
      anterior: hashDe(this.bloques.at(-1)),
      transacciones: [premio, ...pagos],
      nonce: 0,
    };
    while (!hashDe(bloque).startsWith("0".repeat(DIFICULTAD))) bloque.nonce++;
    const nueva = [...this.bloques, bloque];
    Cadena.revisar(nueva); // un bloque malo no entra
    this.bloques = nueva;
  }

  // Con la misma dificultad, más bloques es más trabajo.
  recibir(otra) {
    if (otra.length <= this.bloques.length) return false;
    Cadena.revisar(otra);
    this.bloques = structuredClone(otra);
    return true;
  }

  saldo(quien) {
    return Cadena.revisar(this.bloques).get(quien) ?? 0;
  }
}

const intentar = (accion) => {
  try {
    return accion();
  } catch (error) {
    return error.message;
  }
};

const ana = new Cartera();
const luis = new Cartera();
const nodo = new Cadena();

nodo.minar(ana.direccion);
const pago = ana.pagar(luis.direccion, 20, 0);
nodo.minar(ana.direccion, [pago]);
console.log(nodo.saldo(ana.direccion)); // 80
console.log(nodo.saldo(luis.direccion)); // 20

// Tres trampas
console.log(intentar(() => nodo.minar(luis.direccion, [pago]))); // transacción repetida
const inflado = { ...ana.pagar(luis.direccion, 1, 1), cantidad: 60 };
console.log(intentar(() => nodo.minar(luis.direccion, [inflado]))); // firma falsa
const falsa = structuredClone(nodo.bloques);
falsa[1].transacciones[0].a = luis.direccion;
console.log(intentar(() => Cadena.revisar(falsa))); // falta trabajo

// Otro nodo acepta la cadena más larga
const otro = new Cadena();
console.log(otro.recibir(nodo.bloques)); // true
console.log(otro.saldo(luis.direccion)); // 20
```

## Qué observar

- **No hay una tabla de saldos.** Se deducen recorriendo la historia desde el principio.
- Cada trampa choca con una comprobación distinta: el nonce, la firma y el trabajo. Al cambiar el
  bloque 1 cambia su hash, así que habría que volver a minarlo, y también todos los siguientes.
- Nadie da permiso: cada nodo **revisa por su cuenta** lo que recibe.

## Lo que le falta para ser real

| Aquí | En una red de verdad |
|---|---|
| Todo en un proceso | miles de nodos que hablan entre sí |
| Dificultad fija | se ajusta al tiempo entre bloques |
| Revisa todo en cada paso | guarda el estado y solo revisa lo nuevo |
| Sin comisiones ni mempool | un mercado por el espacio de cada bloque |

## Ampliaciones

1. Añade una comisión a cada pago y dásela a quien mina.
2. Guarda la raíz de [Merkle](arbol_merkle.md) en el bloque en vez de todas las transacciones.
3. Ajusta `DIFICULTAD` cada diez bloques para tardar un segundo en cada uno.
4. Levanta dos nodos con `node:http`, haz que se separen y mira cuál gana.
