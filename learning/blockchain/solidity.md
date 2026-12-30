# Primeros pasos con Solidity

Solidity es el lenguaje más usado para contratos de Ethereum. Se parece a JavaScript, con tipos.
Puedes probarlo en el navegador, sin instalar nada, en [Remix](https://remix.ethereum.org).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity >=0.8.20 <0.10.0;

contract Hucha {
    address public immutable dueno;
    mapping(address => uint256) public aportado;
    uint256 public total;

    event Aporte(address indexed quien, uint256 cantidad);

    error SoloElDueno();
    error SinDinero();
    error EnvioFallido();

    constructor() {
        dueno = msg.sender;
    }

    modifier soloDueno() {
        if (msg.sender != dueno) revert SoloElDueno();
        _;
    }

    function aportar() external payable {
        if (msg.value == 0) revert SinDinero();
        aportado[msg.sender] += msg.value;
        total += msg.value;
        emit Aporte(msg.sender, msg.value);
    }

    function romper() external soloDueno {
        uint256 saldo = address(this).balance;
        (bool bien, ) = dueno.call{value: saldo}("");
        if (!bien) revert EnvioFallido();
    }
}
```

## Pieza a pieza

| Código | Qué es |
|---|---|
| `mapping(address => uint256)` | un diccionario; lo que no existe vale 0 |
| `msg.sender` | quién llama |
| `msg.value` | cuánto dinero envía, en wei |
| `payable` | la función acepta dinero; sin ella, se rechaza |
| `modifier` | una comprobación reutilizable; `_` es el cuerpo de la función |
| `revert` | cancela y deshace **todo** lo hecho en la transacción |
| `immutable` | se fija al desplegar; más barato de leer |

## Quién puede llamar

| Palabra | Desde |
|---|---|
| `external` | fuera |
| `public` | fuera y dentro |
| `internal` | dentro y en los contratos que heredan |
| `private` | solo este contrato |

`private` impide que **otro contrato** lo use. No lo oculta: cualquiera puede leerlo de la cadena.

## view y pure

- `view` lee el estado y no lo cambia. Llamarla desde fuera es gratis.
- `pure` ni siquiera lo lee: solo calcula con sus argumentos.

## Dónde viven los datos

```solidity
// SPDX-License-Identifier: MIT
pragma solidity >=0.8.20 <0.10.0;

contract Notas {
    string[] private notas; // storage: en la cadena, caro

    function guardar(string calldata nota) external {
        notas.push(nota);
    }

    function ver(uint256 indice) external view returns (string memory) {
        return notas[indice];
    }

    function cuantas() external view returns (uint256) {
        return notas.length;
    }
}
```

`calldata` son los datos de la llamada, de solo lectura y baratos. `memory` dura lo que la función.
`storage` permanece.

## Números

No hay decimales. Las cantidades son enteros en la unidad mínima: `1 ether` es 10¹⁸. Desde la 0.8,
pasarse del máximo cancela la transacción. **Multiplica antes de dividir**: `5 / 2 * 2` da 4.

## Bucles

Recorrer una lista que crece es peligroso: un día costará más gas del que cabe en un bloque y la
función dejará de funcionar para siempre. Que cada persona retire lo suyo en vez de pagar a todas.

## Error común

Escribir un token o un control de permisos desde cero. Las bibliotecas de **OpenZeppelin** están
revisadas y probadas: aprende cómo funcionan y usa las suyas.

Sigue con los [tokens](tokens.md).
