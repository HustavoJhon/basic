# Webhooks

Con una API normal, tú preguntas: «¿ya se pagó?», «¿y ahora?». Con un **webhook**, el otro
sistema te avisa: hace un `POST` a una dirección tuya cuando ocurre algo.

```text
Pasarela ──POST /webhooks/pagos──▶ Tu API
          {"id": "evt_1", "tipo": "pago.completado", "pedido": 7}
          ◀──────── 200 ─────────
```

## Comprobar quién llama

Tu dirección es pública: cualquiera puede enviar «pago completado». El emisor firma el cuerpo
con un secreto que solo conocéis los dos.

```js
import { createHmac, timingSafeEqual } from "node:crypto";

const secreto = "solo-para-el-ejemplo";
const firmar = (texto) => createHmac("sha256", secreto).update(texto).digest("hex");

function valida(cuerpo, momento, firma, ahora = Date.now()) {
  if (Math.abs(ahora - momento) > 5 * 60_000) return false; // aviso viejo
  const esperada = Buffer.from(firmar(`${momento}.${cuerpo}`));
  const recibida = Buffer.from(firma);
  return esperada.length === recibida.length && timingSafeEqual(esperada, recibida);
}

const cuerpo = '{"id":"evt_1","pedido":7}';
const momento = Date.now();
const firma = firmar(`${momento}.${cuerpo}`);
console.log(valida(cuerpo, momento, firma)); // true
console.log(valida(cuerpo.replace("7", "8"), momento, firma)); // false
console.log(valida(cuerpo, momento - 600_000, firma)); // false
```

- Se firma el cuerpo **tal como llegó**. Si lo conviertes a objeto y vuelves a texto, cambian
  los espacios y la firma no coincide.
- La hora dentro de la firma impide reenviar un aviso antiguo.
- `timingSafeEqual` tarda lo mismo acierte o no, y no da pistas.

## Los avisos se repiten

Si no respondes a tiempo, el emisor lo intenta otra vez. Recibirás duplicados y a veces en
otro orden:

```js
const procesados = new Set();
const enviados = [];

function recibir(evento) {
  if (procesados.has(evento.id)) return "repetido";
  procesados.add(evento.id);
  enviados.push(evento.pedido);
  return "procesado";
}

console.log(recibir({ id: "evt_1", pedido: 7 })); // procesado
console.log(recibir({ id: "evt_1", pedido: 7 })); // repetido
console.log(enviados.length); // 1
```

## Responder rápido

Guarda el aviso, responde `200` y haz el trabajo después. Si envías correos y generas la
factura antes de contestar, el emisor pensará que has fallado y repetirá.

## Probar en local

Tu equipo no es visible desde internet. Las opciones: el simulador del proveedor, un túnel
temporal (`cloudflared`, `ngrok`) o guardar un aviso real y reenviarlo con `curl`.

## Si eres tú quien los envía

- Un identificador único y la fecha en cada evento.
- Firma, reintentos con espera creciente y un registro de entregas que el cliente pueda ver.
- Cuidado con la dirección que te dan: alguien pondrá `http://localhost/admin`. Rechaza las
  direcciones internas.

## Error común

Fiarse del contenido para algo importante. Ante la duda, usa el aviso como señal y **pregunta
a la API** el estado real del pago.

Sigue con las [pruebas](pruebas.md).
