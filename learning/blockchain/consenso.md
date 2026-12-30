# Consenso: ponerse de acuerdo sin jefe

Miles de ordenadores guardan la misma lista y algunos mienten. El **consenso** decide cuál es el
siguiente bloque y hace que mentir salga caro.

El problema es que crear mil identidades es gratis (**ataque Sybil**): no se puede votar «un
ordenador, un voto». Hay que votar con algo escaso.

## Prueba de trabajo (PoW)

Lo escaso es la **energía**. Se busca un número que haga que el hash empiece por varios ceros:

```js
import { createHash } from "node:crypto";

const hash = (texto) => createHash("sha256").update(texto).digest("hex");

function minar(datos, dificultad) {
  const meta = "0".repeat(dificultad);
  for (let nonce = 0; ; nonce++) {
    const resultado = hash(`${datos}:${nonce}`);
    if (resultado.startsWith(meta)) return { nonce, resultado };
  }
}

const { nonce, resultado } = minar("bloque 1", 4);
console.log(resultado.startsWith("0000")); // true
console.log(hash(`bloque 1:${nonce}`) === resultado); // true
```

Encontrarlo cuesta decenas de miles de intentos; comprobarlo, uno. Cada cero más multiplica el
trabajo por 16.

Bitcoin ajusta la dificultad cada 2016 bloques para que salga uno cada diez minutos. Si aparecen
dos a la vez, gana la cadena con más trabajo acumulado y la otra se descarta.

## Prueba de participación (PoS)

Lo escaso es el **dinero depositado**. Los validadores bloquean una fianza, se elige al azar quién
propone y los demás votan. Quien firma dos versiones distintas pierde parte de la fianza
(*slashing*).

Ethereum cambió a este sistema en 2022 y redujo su consumo de energía en más de un 99 %.

| | PoW | PoS |
|---|---|---|
| Atacar cuesta | equipos y electricidad | comprar fianza y perderla |
| Consumo | enorme | el de un servidor |
| Final de un bloque | cada vez más probable | definitivo tras los votos |
| Crítica | gasto y concentración en grandes minas | más dinero, más influencia |

## El ataque del 51 %

Con la mayoría del poder se puede **deshacer** un pago reciente propio y volver a gastarlo, o no
dejar pasar transacciones. No se puede crear dinero de la nada ni gastar el de otros: eso exige sus
firmas, y los demás nodos rechazarían el bloque.

En redes grandes es carísimo. En las pequeñas ha ocurrido varias veces.

## Redes con permiso

Si los participantes se conocen (bancos, empresas), no hace falta nada de esto. Bastan algoritmos
de votación como **Raft**, que tolera caídas, o **PBFT**, que tolera a menos de un tercio de
mentirosos. Son rápidos y no gastan.

## Error común

«La blockchain es inmutable». Es **muy cara de cambiar**, que no es lo mismo, y una comunidad puede
decidir cambiar las reglas. Si no se pone de acuerdo, la red se divide en dos (*hard fork*).

Sigue con [Ethereum y el gas](ethereum.md).
