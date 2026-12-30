# Claves, firmas y carteras

En una blockchain no hay usuarios ni contraseñas. Quien puede **firmar** con la clave privada de una
dirección controla lo que hay en ella.

```text
clave privada ──▶ clave pública ──▶ dirección
   (secreta)        (se comparte)     (resumen corto)
        ◀── imposible en la práctica ──
```

## Firmar y comprobar

```js
import { generateKeyPairSync, sign, verify, createHash } from "node:crypto";

const { privateKey, publicKey } = generateKeyPairSync("ec", { namedCurve: "secp256k1" });

const orden = Buffer.from(JSON.stringify({ a: "luis", cantidad: 4, nonce: 0 }));
const firma = sign("sha256", orden, privateKey);

console.log(verify("sha256", orden, publicKey, firma)); // true

const cambiada = Buffer.from(JSON.stringify({ a: "eva", cantidad: 4, nonce: 0 }));
console.log(verify("sha256", cambiada, publicKey, firma)); // false

const publica = publicKey.export({ type: "spki", format: "der" });
const direccion = createHash("sha256").update(publica).digest("hex").slice(0, 40);
console.log(direccion.length); // 40
```

`secp256k1` es la curva de Bitcoin y Ethereum. La firma demuestra tres cosas: que la hizo quien
tiene la clave, que el mensaje no ha cambiado y que no lo puede negar. **La clave nunca viaja.**

> La dirección de este ejemplo es una simplificación. Cada red usa su propio cálculo, con más pasos
> y dígitos de control.

## Firmar no es cifrar

La transacción y su contenido son **públicos**. La firma prueba quién la envía, no la oculta. Quien
relacione una dirección contigo verá todo su historial.

## La frase semilla

Las carteras generan 12 o 24 palabras de las que salen todas tus claves, siempre las mismas y en el
mismo orden. Con ellas recuperas la cartera en otro aparato. Y quien las lea, también.

- Escríbelas en papel. Ni foto, ni nube, ni correo.
- **Nadie legítimo te las pedirá nunca.** Ni el soporte, ni una web, ni un formulario.
- Si se pierden, no hay «he olvidado mi contraseña».

## Tipos de cartera

| Tipo | Quién tiene la clave | Para |
|---|---|---|
| Caliente (app, extensión) | tú, en un aparato conectado | cantidades pequeñas |
| Fría (dispositivo físico) | tú, y no sale de él | ahorros |
| Custodia (una plataforma) | la empresa | comodidad; dependes de ella |
| Multifirma (2 de 3) | repartida | empresas y grupos |

«Si no son tus claves, no son tus monedas»: en una plataforma tienes una promesa de pago.

## Error común

Firmar sin leer. Una web puede pedir una firma que **autoriza a gastar tus tokens** más adelante.
Comprueba qué autorizas y a quién, y usa una cartera aparte con poco dinero para probar cosas.

Sigue con el [consenso](consenso.md).
