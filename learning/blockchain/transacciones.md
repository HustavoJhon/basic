# Transacciones y saldos

Una transacción es una orden firmada: «paso esto a esta dirección». Hay dos maneras de llevar las
cuentas.

## Modelo de cuentas (Ethereum)

Como un banco: cada dirección tiene un saldo y se resta y se suma.

```js
const saldos = new Map([["ana", 10], ["luis", 0]]);
const nonces = new Map();

function transferir({ de, a, cantidad, nonce }) {
  if (nonce !== (nonces.get(de) ?? 0)) return "nonce incorrecto";
  if (!(cantidad > 0) || (saldos.get(de) ?? 0) < cantidad) return "sin saldo";
  nonces.set(de, nonce + 1);
  saldos.set(de, saldos.get(de) - cantidad);
  saldos.set(a, (saldos.get(a) ?? 0) + cantidad);
  return "hecho";
}

const pago = { de: "ana", a: "luis", cantidad: 4, nonce: 0 };
console.log(transferir(pago)); // hecho
console.log(transferir(pago)); // nonce incorrecto
console.log(saldos.get("ana")); // 6
```

El **nonce** es el número de orden de cada cuenta. Sin él, quien recibe el pago podría reenviar la
misma orden firmada hasta vaciarla.

## Modelo UTXO (Bitcoin)

No hay saldos, sino **monedas sin gastar** (*unspent transaction outputs*). Como el efectivo: con
un billete de 10 pagas 4 y te devuelven 6. La moneda vieja se destruye y nacen dos.

```js
const sinGastar = new Map([["m1", { dueno: "ana", valor: 10 }]]);

function gastar(entradas, salidas) {
  if (new Set(entradas).size !== entradas.length) return "entrada repetida";
  const monedas = entradas.map((id) => sinGastar.get(id));
  if (monedas.includes(undefined)) return "ya gastada";
  const suma = (lista) => lista.reduce((total, m) => total + m.valor, 0);
  const comision = suma(monedas) - suma(salidas);
  if (comision < 0) return "gasta más de lo que tiene";
  entradas.forEach((id) => sinGastar.delete(id));
  salidas.forEach((salida, i) => sinGastar.set(`${entradas[0]}-${i}`, salida));
  return `hecho, comisión ${comision}`;
}

const salidas = [
  { dueno: "luis", valor: 4 },
  { dueno: "ana", valor: 5 }, // el cambio, para ella misma
];
console.log(gastar(["m1"], salidas)); // hecho, comisión 1
console.log(gastar(["m1"], salidas)); // ya gastada
```

La **comisión** no se escribe: es lo que sobra entre entradas y salidas.

| | Cuentas | UTXO |
|---|---|---|
| Más fácil para | contratos con estado | comprobar pagos en paralelo |
| Evita la repetición con | nonce | cada moneda se gasta una vez |

## La vida de una transacción

1. Tu cartera la crea y la **firma** en tu equipo.
2. Se reparte por la red y espera en la **mempool**.
3. Un productor de bloques la elige, normalmente por la comisión.
4. Entra en un bloque: una **confirmación**. Cada bloque encima añade otra.

Con más confirmaciones es más difícil deshacerla. En Bitcoin se suele esperar a seis (alrededor de
una hora) para cantidades importantes; en Ethereum, a que el bloque sea **definitivo**, unos
minutos.

## Errores comunes

- **No hay vuelta atrás.** Si te equivocas de dirección, nadie puede anularlo.
- Dar por cobrado un pago que aún está en la mempool: se puede sustituir por otro.
- Guardar cantidades con decimales. Se usan enteros en la unidad mínima: 1 BTC son 100 000 000
  satoshis y 1 ETH, 10¹⁸ wei. En JavaScript, `BigInt`.

Sigue con las [claves y firmas](claves_y_firmas.md).
