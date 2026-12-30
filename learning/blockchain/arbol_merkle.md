# Árboles de Merkle

Un bloque puede tener miles de transacciones. ¿Cómo demuestras que la tuya está dentro sin
descargarlas todas? Con un **árbol de Merkle**: se resumen de dos en dos hasta que queda un solo
hash, la **raíz**, que se guarda en la cabecera del bloque.

```text
              raíz = H(AB + CD)
             /                 \
      AB = H(A + B)       CD = H(C + D)
       /       \            /       \
     H(tx1)  H(tx2)      H(tx3)   H(tx4)
```

Cambiar una sola transacción cambia todos los hashes hasta la raíz.

## Construirlo

```js
import { createHash } from "node:crypto";

const hash = (texto) => createHash("sha256").update(texto).digest("hex");

function niveles(transacciones) {
  let nivel = transacciones.map((tx) => hash(`0:${tx}`));
  const todos = [nivel];
  while (nivel.length > 1) {
    const siguiente = [];
    for (let i = 0; i < nivel.length; i += 2) {
      const derecha = nivel[i + 1] ?? nivel[i]; // impar: se repite el último
      siguiente.push(hash(`1:${nivel[i]}${derecha}`));
    }
    nivel = siguiente;
    todos.push(nivel);
  }
  return todos;
}

const raizDe = (transacciones) => niveles(transacciones).at(-1)[0];

// Los «vecinos» que hacen falta para rehacer el camino hasta la raíz.
function prueba(transacciones, indice) {
  const camino = [];
  for (const nivel of niveles(transacciones).slice(0, -1)) {
    const izquierda = indice % 2 === 1;
    const vecino = izquierda ? nivel[indice - 1] : (nivel[indice + 1] ?? nivel[indice]);
    camino.push({ vecino, izquierda });
    indice = Math.floor(indice / 2);
  }
  return camino;
}

function verificar(tx, camino, raiz) {
  let actual = hash(`0:${tx}`);
  for (const { vecino, izquierda } of camino) {
    actual = hash(izquierda ? `1:${vecino}${actual}` : `1:${actual}${vecino}`);
  }
  return actual === raiz;
}

const txs = ["ana→luis 5", "luis→eva 2", "eva→ana 1", "ana→eva 3"];
const raiz = raizDe(txs);
const camino = prueba(txs, 2);
console.log(camino.length); // 2
console.log(verificar("eva→ana 1", camino, raiz)); // true
console.log(verificar("eva→ana 100", camino, raiz)); // false
```

`0:` y `1:` distinguen hojas de nodos intermedios: impiden hacer pasar un hash interno por una
transacción.

## Por qué es tan útil

La prueba crece muy despacio: cada nivel duplica las transacciones y añade un solo hash.

| Transacciones | Hashes en la prueba |
|---|---|
| 4 | 2 |
| 1024 | 10 |
| 1 048 576 | 20 |

Una cartera en el móvil descarga solo las cabeceras y pide la prueba de sus pagos. Se llama
**cliente ligero**.

## Fuera de blockchain

Git identifica así las carpetas y los commits, y también lo usan IPFS, BitTorrent y las bases de
datos que comparan copias para encontrar qué parte difiere.

## Error común

Creer que la prueba dice que la transacción es **válida**. Solo dice que está en el bloque. Que el
bloque sea bueno lo garantiza el consenso.

Sigue con las [transacciones](transacciones.md).
