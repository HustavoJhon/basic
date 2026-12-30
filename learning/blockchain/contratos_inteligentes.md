# Contratos inteligentes

Un contrato inteligente es un programa con dinero dentro y unas reglas que nadie puede saltarse,
tampoco quien lo escribió. Ni es un contrato legal ni es inteligente: hace exactamente lo que dice
el código.

## La idea, sin blockchain

Un depósito entre comprador y vendedor. El dinero queda retenido hasta que el comprador confirma o
vence el plazo:

```js
class Deposito {
  constructor(comprador, vendedor, importe, vence) {
    Object.assign(this, { comprador, vendedor, importe, vence, estado: "retenido" });
  }
  confirmar(quien) {
    this.#exigir(this.estado === "retenido", "ya se cerró");
    this.#exigir(quien === this.comprador, "solo el comprador");
    this.estado = "pagado";
    return { a: this.vendedor, importe: this.importe };
  }
  recuperar(quien, ahora) {
    this.#exigir(this.estado === "retenido", "ya se cerró");
    this.#exigir(quien === this.comprador, "solo el comprador");
    this.#exigir(ahora >= this.vence, "todavía no ha vencido");
    this.estado = "devuelto";
    return { a: this.comprador, importe: this.importe };
  }
  #exigir(condicion, motivo) {
    if (!condicion) throw new Error(motivo);
  }
}

const deposito = new Deposito("ana", "luis", 50, 100);
const intentar = (accion) => {
  try {
    return accion();
  } catch (error) {
    return error.message;
  }
};
console.log(intentar(() => deposito.confirmar("luis"))); // solo el comprador
console.log(intentar(() => deposito.recuperar("ana", 20))); // todavía no ha vencido
console.log(intentar(() => deposito.confirmar("ana"))); // { a: 'luis', importe: 50 }
console.log(intentar(() => deposito.confirmar("ana"))); // ya se cerró
```

En un servidor normal, quien lo administra podría cambiar `estado` a mano. En la cadena, el código y
los datos están a la vista y solo cambian por estas funciones.

Fíjate en la forma: **comprobar, cambiar el estado y, al final, mover el dinero**. Ese orden es la
defensa principal contra el ataque más conocido, que verás en [seguridad](seguridad.md).

## La vida de un contrato

1. Se escribe, casi siempre en **Solidity**, y se compila.
2. Se **despliega** con una transacción. Recibe una dirección.
3. Cualquiera lo llama. Leer es gratis; cambiar algo cuesta gas.
4. Se queda ahí. Para «actualizarlo» se despliega otro o se usa un intermediario (*proxy*), y
   entonces hay que confiar en quien puede cambiarlo.

## Para qué se usan

| Uso | Ejemplo |
|---|---|
| Tokens | monedas estables, puntos, entradas |
| Intercambios | cambiar un token por otro sin intermediario |
| Préstamos | con garantía, que se liquida sola si baja de valor |
| Votaciones | decisiones de un grupo (DAO) |
| Registros | nombres, certificados |

## Lo que no resuelven

Si el contrato dice «paga cuando llegue el paquete», alguien tiene que decirle que llegó. La cadena
garantiza que se cumplen las reglas, **no que los datos sean verdad**.

Y si el código tiene un fallo, el fallo también se cumple.

## Error común

Usar uno cuando las dos partes ya confían en un tercero, o cuando la ley puede resolver el
conflicto. Una base de datos y un contrato en papel son más baratos y se pueden corregir.

Sigue con [Solidity](solidity.md).
