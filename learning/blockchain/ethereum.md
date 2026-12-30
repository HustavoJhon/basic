# Ethereum: cuentas, gas y la EVM

Bitcoin guarda una lista de pagos. Ethereum añade **programas** que viven en la cadena. Miles de
nodos ejecutan el mismo código y deben obtener el mismo resultado: es un ordenador muy lento, muy
caro y que nadie puede apagar solo.

## Dos tipos de cuenta

| | Personal (EOA) | Contrato |
|---|---|---|
| La controla | una clave privada | su código |
| Puede empezar una transacción | sí | no, solo responder a una |
| Guarda | saldo y nonce | saldo, código y datos |

Un contrato **no se despierta solo**: no hay tareas programadas. Alguien tiene que llamarlo y pagar.

## Gas

Un bucle infinito pararía la red. Por eso cada operación cuesta **gas**, y quien llama fija un
máximo. Si se acaba, todo se deshace, pero el gas gastado se paga igual.

```js
const GWEI = 10n ** 9n;
const ETH = 10n ** 18n;

function coste({ gasUsado, tarifaBase, propina }) {
  return gasUsado * (tarifaBase + propina);
}

const transferencia = coste({
  gasUsado: 21_000n, // lo que cuesta un envío simple
  tarifaBase: 10n * GWEI,
  propina: 1n * GWEI,
});
console.log(transferencia); // 231000000000000n
console.log(Number(transferencia) / Number(ETH)); // 0.000231
```

- **Tarifa base:** la fija la red según lo llenos que estén los bloques, y se destruye.
- **Propina:** para quien te incluye antes.

Escribir un dato nuevo cuesta miles de veces más que una suma. Por eso los contratos guardan lo
mínimo.

## Lo que un contrato no puede hacer

- **Llamar a internet.** Cada nodo podría recibir una respuesta distinta. Los datos de fuera los
  escribe un **oráculo**, y hay que decidir si te fías de él.
- **Guardar un secreto.** Todo es público, también las variables `private`.
- **Generar azar de verdad.** Quien propone el bloque puede influir. Se usan servicios específicos.
- **Corregirse.** El código publicado no cambia, salvo que se prevea un mecanismo para sustituirlo.

## Eventos

Los contratos emiten **eventos**: registros baratos que no pueden leer otros contratos, pero sí las
aplicaciones. Una web sabe así que hubo una transferencia sin revisar toda la cadena.

## Cómo se une una aplicación

```text
Web ──▶ Cartera (firma) ──▶ Nodo RPC ──▶ Red
 └───────── lee estado y eventos ◀┘
```

Bibliotecas como `viem` o `ethers` hablan con el nodo por JSON-RPC.

## Redes de prueba

Con Anvil o Hardhat tienes una cadena en tu equipo, con cuentas llenas de dinero falso. Después se
prueba en una red pública de ensayo, como Sepolia. La red real, al final.

## Error común

Meter toda la aplicación en la cadena. Fotos, textos y búsquedas van en un servidor normal o en
IPFS; en la cadena, solo aquello en lo que varias partes no se fían unas de otras.

Sigue con los [contratos inteligentes](contratos_inteligentes.md).
