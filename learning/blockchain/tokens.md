# Tokens: ERC-20 y NFT

Un token no es una moneda que viaja: es **una fila en la tabla de un contrato**. «Tener 100 USDC»
significa que el contrato de USDC tiene apuntado `saldos[tú] = 100`.

## Por qué hay estándares

Si todos los tokens tienen las mismas funciones, cualquier cartera o tienda sirve para todos.

| Estándar | Para | Ejemplo |
|---|---|---|
| ERC-20 | unidades iguales entre sí | monedas estables, votos |
| ERC-721 | cada una es única (NFT) | una entrada numerada, un nombre |
| ERC-1155 | de las dos clases en un contrato | objetos de un juego |

## Un ERC-20 para entenderlo

```solidity
// SPDX-License-Identifier: MIT
pragma solidity >=0.8.20 <0.10.0;

contract Puntos {
    string public constant name = "Puntos";
    string public constant symbol = "PTS";
    uint8 public constant decimals = 18;
    uint256 public totalSupply;

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);

    error SaldoInsuficiente();
    error PermisoInsuficiente();
    error DireccionVacia();

    constructor(uint256 cantidad) {
        totalSupply = cantidad;
        balanceOf[msg.sender] = cantidad;
        emit Transfer(address(0), msg.sender, cantidad);
    }

    function transfer(address to, uint256 value) external returns (bool) {
        _mover(msg.sender, to, value);
        return true;
    }

    function approve(address spender, uint256 value) external returns (bool) {
        allowance[msg.sender][spender] = value;
        emit Approval(msg.sender, spender, value);
        return true;
    }

    function transferFrom(address from, address to, uint256 value) external returns (bool) {
        uint256 permitido = allowance[from][msg.sender];
        if (permitido < value) revert PermisoInsuficiente();
        allowance[from][msg.sender] = permitido - value;
        _mover(from, to, value);
        return true;
    }

    function _mover(address from, address to, uint256 value) private {
        if (to == address(0)) revert DireccionVacia();
        if (balanceOf[from] < value) revert SaldoInsuficiente();
        balanceOf[from] -= value;
        balanceOf[to] += value;
        emit Transfer(from, to, value);
    }
}
```

Es para estudiar. En un proyecto se hereda del de OpenZeppelin.

## approve y transferFrom

Un contrato no puede coger tus tokens. Primero le das permiso y después los mueve él:

```text
1. Tú  → token:   approve(tienda, 50)
2. Tú  → tienda:  comprar()
3. Tienda → token: transferFrom(tú, tienda, 50)
```

Muchas webs piden permiso **ilimitado** por comodidad. Si esa tienda tiene un fallo, o era una
trampa, pueden vaciarte el token meses después. Da solo lo necesario y revoca lo que no uses.

## decimals

La cadena guarda enteros. Con `decimals = 18`, «1 PTS» son 10¹⁸ unidades. No todos usan 18: USDC
usa 6. Suponerlo provoca errores de un billón.

## NFT

En ERC-721 cada número tiene un dueño: `ownerOf(7)`. El contrato suele guardar solo un **enlace** a
la imagen. Comprar un NFT da la propiedad de ese registro, no los derechos de autor, y si el enlace
deja de funcionar, la imagen desaparece.

## Monedas estables

- **Respaldadas** por dinero en un banco: confías en la empresa.
- **Con garantía** en otras criptomonedas, por más valor del que emiten.
- **Algorítmicas**, sin respaldo real: varias se han hundido por completo en días.

## Error común

Enviar tokens a la dirección del propio contrato del token. Si no se previó, se quedan ahí para
siempre.

Sigue con la [seguridad](seguridad.md).
