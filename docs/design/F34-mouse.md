# F34 — Ratón

Toda la aplicación se puede recorrer con clics. El teclado sigue siendo la forma principal y no
cambia nada de él.

## Un solo camino

Al dibujar, cada pieza apunta en `ui/mouse.rs` las zonas que se pueden pulsar y qué hace cada una.
Un clic busca la última zona apuntada que cubre la celda, que es la que está encima. Casi todas
equivalen a una tecla repetida: elegir la tercera fila por debajo es pulsar `↓` tres veces. Así el
ratón pasa por `handle_key` y no puede hacer algo distinto que el teclado.

- `components::list` apunta sus filas sola. Los títulos y separadores se marcan con `Row::fixed`.
- `mouse::hints` hace pulsables las pistas ya dibujadas: busca su texto en el buffer, de modo que
  no importa cómo estén alineadas.
- `components::modal` tapa la pantalla: pulsar fuera de una ventana la cierra. La excepción es la
  de nota nueva, donde se perdería lo escrito.

El registro es una variable del hilo que dibuja. Pasarlo por parámetro obligaría a dar el estado
de la interfaz a todos los componentes.

## Decisiones

- **Primer clic elige, segundo abre.** El primero enseña el detalle, como `j` y `k`.
- **La lista no se mueve tras un clic.** Con el teclado se centra en la fila elegida; con el ratón
  eso apartaría la fila del puntero y el segundo clic caería en otra.
- **La rueda se detiene en los extremos**, aunque `↓` dé la vuelta.
- **Sin eventos de movimiento.** Se piden solo pulsaciones y rueda (modos 1000 y 1006): cada evento
  redibuja la pantalla y no hay nada que mostrar al pasar por encima.

Se desactiva con `mouse = false` en `[ui]`.
