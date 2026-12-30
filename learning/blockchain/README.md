# Blockchain

![Blockchain.com](https://img.shields.io/badge/Blockchain.com-121D33?style=for-the-badge&logo=blockchaindotcom&logoColor=white)
![Ethereum](https://img.shields.io/badge/Ethereum-3C3C3D?style=for-the-badge&logo=ethereum&logoColor=white)

Blockchain es una tecnología de registro distribuido que permite almacenar transacciones de forma inmutable y verificable en una red descentralizada.

## Conceptos clave

- **Bloque**: conjunto de transacciones agrupadas y selladas criptográficamente.
- **Cadena**: cada bloque referencia al anterior mediante un hash.
- **Descentralización**: la red se mantiene por múltiples nodos.
- **Consenso**: mecanismo para acordar el estado válido (PoW, PoS, etc.).
- **Contrato inteligente**: programa que se ejecuta en la blockchain.

## Usos comunes

- Criptomonedas y transferencias de valor.
- Contratos inteligentes y aplicaciones descentralizadas (dApps).
- Tokens y NFTs.
- Trazabilidad y registros auditables.

## Orden de lectura

### Fundamentos

1. [El hash y la cadena](como_funciona.md): cómo se enlazan los bloques.
2. [Árboles de Merkle](arbol_merkle.md): demostrar que algo está en un bloque sin descargarlo.

### Funcionamiento

3. [Transacciones y saldos](transacciones.md): de la firma a la confirmación.
4. [Claves y carteras](claves_y_firmas.md): quién puede mover los fondos.
5. [Consenso](consenso.md): cómo se ponen de acuerdo los nodos.

### Ethereum y contratos

6. [Ethereum, gas y la EVM](ethereum.md): un ordenador lento, caro y que nadie puede apagar solo.
7. [Contratos inteligentes](contratos_inteligentes.md): programas que se ejecutan en la red.
8. [Primeros pasos con Solidity](solidity.md): el lenguaje de los contratos de Ethereum.
9. [Tokens: ERC-20 y NFT](tokens.md): una fila en la tabla de un contrato.
10. [Seguridad en contratos](seguridad.md): los fallos que vacían un contrato y cómo evitarlos.
11. [Segundas capas](escalado.md): más transacciones sin perder la seguridad de la cadena.

### Proyectos integradores

12. [Tu propia blockchain](proyecto.md): firmas, bloques, minería y saldos en cien líneas.

## Recursos

- [Ethereum Docs](https://ethereum.org/en/developers/docs/)
- [Bitcoin Whitepaper](https://bitcoin.org/bitcoin.pdf)
