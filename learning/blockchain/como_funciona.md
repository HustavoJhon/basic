# Cómo funciona una blockchain

## 1. El hash: una huella digital

Una función hash convierte cualquier texto en un valor de longitud fija. El mismo
texto da siempre el mismo resultado, y un cambio mínimo lo altera por completo.

## 2. La cadena

Cada bloque guarda el hash del anterior:

```text
Bloque 1            Bloque 2            Bloque 3
anterior: 0         anterior: a1f…      anterior: 7c2…
hash: a1f…  ◀────── hash: 7c2…  ◀────── hash: e90…
```

Si alguien cambia el bloque 1, su hash cambia y el bloque 2 deja de encajar.

```js
const { createHash } = require("node:crypto");

const hash = (b) =>
  createHash("sha256").update(b.indice + b.datos + b.anterior).digest("hex");

const cadena = [];
for (const datos of ["génesis", "Ada paga 5", "Alan paga 3"]) {
  const bloque = { indice: cadena.length, datos, anterior: cadena.at(-1)?.hash ?? "0" };
  cadena.push({ ...bloque, hash: hash(bloque) });
}

const esValida = () =>
  cadena.every((b, i) => b.hash === hash(b) && (i === 0 || b.anterior === cadena[i - 1].hash));

console.log(esValida()); // true
cadena[1].datos = "Ada paga 500";
console.log(esValida()); // false
```

Este ejemplo solo detecta cambios. Una blockchain real añade una red de nodos,
firmas y consenso para que nadie pueda rehacer la cadena por su cuenta.

## 3. Una transacción, paso a paso

1. La firmas con tu **clave privada**.
2. Se envía a los nodos de la red.
3. Cada nodo comprueba la firma y el saldo.
4. Un minero o validador la incluye en un bloque.
5. El resto comprueba el bloque y lo añade.

## 4. Consenso

| | Proof of Work | Proof of Stake |
|---|---|---|
| Quién propone bloques | Quien resuelve un cálculo costoso | Validadores que depositan fondos |
| Coste de atacar | Energía y máquinas | Fondos que se pueden perder |
| Ejemplo | Bitcoin | Ethereum, desde 2022 |

## 5. Tipos de red

1. **Pública:** cualquiera participa. Bitcoin, Ethereum.
2. **Privada:** la controla una organización.
3. **De consorcio:** la comparten varias organizaciones.

## 6. Claves y carteras

- La **clave pública** permite obtener tu dirección, que puedes compartir.
- La **clave privada** autoriza los pagos. Quien la tenga controla los fondos.
- La **frase semilla** recupera tus claves. No la compartas ni la guardes en la nube.

La cartera no contiene monedas: guarda las claves. Los saldos están en la red.

## 7. ¿Hace falta una blockchain?

Tiene sentido si varias partes **que no confían entre sí** deben compartir un
registro **sin una autoridad central**. Si hay una autoridad aceptada, una base de
datos normal es más rápida, barata y fácil de corregir.

## 8. Límites

- Lo registrado no se puede corregir fácilmente.
- Garantiza que un dato no se alteró, no que fuera cierto al escribirlo.
- Un error en un contrato inteligente puede causar pérdidas irreversibles.
