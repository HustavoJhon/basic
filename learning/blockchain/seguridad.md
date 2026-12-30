# Seguridad en contratos

Un contrato es público, guarda dinero y no se puede parchear en un minuto. Los errores se pagan de
golpe y no hay a quién reclamar.

## Reentrada

Al enviar dinero a un contrato, **se ejecuta su código** antes de que sigas tú. Si aún no has
apuntado que ya cobró, puede volver a llamarte:

```js
class Banco {
  constructor(seguro) {
    this.seguro = seguro;
    this.saldos = new Map([["victima", 90], ["ladron", 10]]);
    this.caja = 100;
  }
  retirar(quien, alRecibir) {
    const saldo = this.saldos.get(quien);
    if (saldo === 0 || this.caja < saldo) return;
    if (this.seguro) this.saldos.set(quien, 0); // apuntar antes de pagar
    this.caja -= saldo;
    alRecibir(); // aquí se ejecuta código ajeno
    if (!this.seguro) this.saldos.set(quien, 0); // demasiado tarde
  }
}

function atacar(banco) {
  const otraVez = () => banco.retirar("ladron", otraVez);
  otraVez();
  return banco.caja;
}

console.log(atacar(new Banco(false))); // 0
console.log(atacar(new Banco(true))); // 90
```

Con un depósito de 10 se lleva los 100. Así se vació *The DAO* en 2016, y Ethereum acabó dividido en
dos.

En Solidity, la defensa es el orden **comprobar → cambiar → llamar**:

```solidity
// SPDX-License-Identifier: MIT
pragma solidity >=0.8.20 <0.10.0;

contract Banco {
    mapping(address => uint256) public saldos;

    function depositar() external payable {
        saldos[msg.sender] += msg.value;
    }

    function retirar() external {
        uint256 saldo = saldos[msg.sender];
        require(saldo > 0, "sin saldo"); // 1. comprobar
        saldos[msg.sender] = 0; //          2. cambiar
        (bool bien, ) = msg.sender.call{value: saldo}(""); // 3. llamar
        require(bien, "envio fallido");
    }
}
```

Además, `ReentrancyGuard` de OpenZeppelin bloquea una segunda entrada.

## Otros fallos frecuentes

| Fallo | Defensa |
|---|---|
| Una función de administrador sin protección | revisar **cada** función externa: ¿quién puede llamarla? |
| `tx.origin` para saber quién llama | `msg.sender`: con `tx.origin` te engaña un intermediario |
| Precio leído de un solo mercado | se puede mover en una transacción; oráculos con varias fuentes |
| Azar con `block.timestamp` | un servicio de azar verificable |
| Bucle sobre una lista sin límite | que cada uno retire lo suyo |
| No mirar el resultado de una llamada | comprobar siempre el `bool` |

## Lo que se ve antes de ocurrir

La mempool es pública. Si envías una compra grande, un programa puede comprar justo antes y vender
justo después (**MEV**, ataque sándwich). Por eso los intercambios piden un **precio máximo**.

## Antes de publicar

1. Pruebas, también de lo que **no** debe poder hacerse. Con Foundry, además, pruebas con valores al
   azar e invariantes: «la suma de saldos nunca supera la caja».
2. Analizador automático, como Slither.
3. Auditoría externa y programa de recompensas.
4. Empezar con un límite de dinero pequeño, y un botón de pausa.
5. La clave de administración, en una multifirma.

Una auditoría reduce el riesgo; no lo elimina.

## Error común

Pensar que nadie mirará tu contrato porque es pequeño. Hay programas que revisan todos los que se
publican.

Sigue con el [escalado](escalado.md).
