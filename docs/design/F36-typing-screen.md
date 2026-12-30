# F36 — La pantalla Teclado

El motor y las medidas son los de [F28](F28-typing-and-python-lab.md). Cambia lo que se ve antes,
durante y después de escribir.

## Lista

- Cada grupo enseña cuántos ejercicios están superados y tiene su color.
- **Ejercicio recomendado**: el primero sin superar; con todos superados, las teclas débiles. `c` lo
  empieza desde cualquier fila.
- La ficha del elegido incluye un trozo de texto de ejemplo.
- **Mapa de fallos**: el teclado pintado según la proporción de fallos de cada tecla (4 % y 10 %).
  Una tecla con menos de cinco pulsaciones no se pinta. Un carácter cuenta en todas las teclas que
  necesita, así que `á` cuenta también en la de la tilde. Usa los mismos recuentos que las teclas
  débiles, donde pesa más lo reciente.
- La evolución son barras con su velocidad debajo; la mejor marca va en otro color.

## Escribir

Desde unas 40 filas, velocidad, precisión, errores y tiempo se ven en grande, junto a la marca que hay
que batir. El texto va en una hoja centrada. Cada tecla lleva el color de su dedo, y las dos manos
comparten colores. En terminales más bajas, las medidas siguen en la cabecera.

## Resultado

**Tu ritmo** reparte la sesión en tramos de al menos tres segundos y da la velocidad de cada uno.
`Session` guarda el instante de cada marca y, al borrar, lo descarta con ella: la media de los tramos
es la velocidad de la sesión. No se guarda en la base de datos ni aparece al traducir de memoria,
donde se piensa entre palabras.
