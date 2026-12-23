# Principios SOLID

Cinco principios para que el código orientado a objetos sea fácil de cambiar.

| Letra | Principio | En una frase |
|---|---|---|
| **S** | Responsabilidad única | Un solo motivo para cambiar |
| **O** | Abierto/cerrado | Ampliar sin modificar lo que ya funciona |
| **L** | Sustitución de Liskov | Un hijo debe poder reemplazar a su padre |
| **I** | Segregación de interfaces | Interfaces pequeñas y concretas |
| **D** | Inversión de dependencias | Depender de abstracciones, no de detalles |

## S. Responsabilidad única

Una clase que calcula la factura, la imprime y la envía por correo cambia por
tres motivos distintos. Sepárala en tres.

## O. Abierto/cerrado

```js
// Cada descuento nuevo se añade aquí, sin tocar `aplicar`.
const descuentos = {
  ninguno: (total) => total,
  estudiante: (total) => total * 0.8,
  cupon: (total) => Math.max(0, total - 10),
};
const aplicar = (tipo, total) => descuentos[tipo](total);

console.log(aplicar("estudiante", 100)); // 80
```

## L. Sustitución de Liskov

Si `Pinguino` hereda de `Ave` y `volar()` lanza un error, todo el código que
espera un `Ave` se rompe. La jerarquía está mal planteada: volar no es algo que
hagan todas las aves.

## I. Segregación de interfaces

Una impresora básica no debería estar obligada a implementar `escanear()`. Es
mejor tener `Imprimible` y `Escaneable` que una interfaz enorme.

## D. Inversión de dependencias

```js
class Registro {
  constructor(notificador) {
    this.notificador = notificador; // cualquier objeto con `enviar`
  }
  alta(usuario) {
    this.notificador.enviar(`Bienvenida, ${usuario}`);
  }
}

const porConsola = { enviar: (texto) => console.log(texto) };
new Registro(porConsola).alta("Ada"); // Bienvenida, Ada
```

`Registro` no sabe si el aviso va por correo, SMS o consola. En esta idea se
apoyan la [hexagonal](hexagonal.md) y [Clean](clean.md).

## Otros principios útiles

- **DRY:** no repitas el mismo conocimiento en dos sitios.
- **KISS:** prefiere la solución más simple que funcione.
- **YAGNI:** no construyas algo hasta que lo necesites.

## Error común

Aplicarlos como leyes. Son guías: si una separación hace el código más difícil de
leer y no resuelve ningún problema, sobra.
