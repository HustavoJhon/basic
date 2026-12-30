# Escalado: segundas capas

Bitcoin admite unas 7 transacciones por segundo y la capa principal de Ethereum, unas decenas. Una
red de tarjetas procesa miles. No es torpeza: es el precio de que **todos comprueben todo**.

## El trilema

Es difícil tener a la vez **seguridad**, **descentralización** y **capacidad**. Con bloques enormes
cabe más, pero solo unos pocos podrían permitirse el equipo para comprobarlos.

La salida habitual: la cadena principal (capa 1) se ocupa de la seguridad, y encima hay capas
rápidas que se apoyan en ella.

## Rollups

Ejecutan las transacciones fuera, publican los datos **comprimidos** en la capa 1 y demuestran que el
resultado es correcto.

```text
1000 transacciones ─▶ Rollup las ejecuta ─▶ capa 1: datos comprimidos + nuevo estado
```

| | Optimistas | De validez (ZK) |
|---|---|---|
| Idea | se da por bueno salvo que alguien lo rebata | cada lote trae una prueba matemática |
| Volver a la capa 1 | alrededor de 7 días, el plazo para protestar | minutos u horas |
| Coste | poco cálculo | generar la prueba es caro |
| Ejemplos | Arbitrum, OP Mainnet, Base | zkSync, Starknet, Scroll |

Muchos siguen teniendo un solo **secuenciador**, que ordena las transacciones: puede pararse o
hacerte esperar, aunque no robarte. L2BEAT publica cuánto ha avanzado cada uno.

## Canales

Dos personas bloquean dinero, se pagan mil veces entre ellas sin tocar la cadena y solo publican el
resultado:

```js
const canal = { ana: 50, luis: 50, version: 0 };

function pagar(canal, de, a, cantidad) {
  if (canal[de] < cantidad) throw new Error("sin fondos en el canal");
  return {
    ...canal,
    [de]: canal[de] - cantidad,
    [a]: canal[a] + cantidad,
    version: canal.version + 1, // manda la más nueva, firmada por los dos
  };
}

let estado = canal;
for (let i = 0; i < 20; i++) estado = pagar(estado, "ana", "luis", 1);
console.log(estado); // { ana: 30, luis: 70, version: 20 }
```

Veinte pagos y solo dos transacciones en la cadena: abrir y cerrar. **Lightning**, en Bitcoin,
encadena canales para pagar a alguien con quien no tienes uno.

## Otras vías

- **Cadenas laterales:** redes aparte con sus propios validadores. Más baratas y con menos
  seguridad: no heredan la de la principal.
- **Otras capas 1** más rápidas, que exigen equipos más potentes.

## Puentes

Pasar un token a otra red suele ser bloquearlo en una y crear una copia en la otra. Esa caja
acumula mucho dinero, y los robos más grandes de la historia de las criptomonedas han sido en
puentes. Usa el oficial de cada red y no dejes en ellos más de lo necesario.

## Error común

Enviar fondos por la red equivocada. La misma dirección existe en muchas cadenas y no todas las
plataformas las aceptan. Comprueba la red y prueba antes con una cantidad mínima.

Sigue con el [proyecto](proyecto.md).
