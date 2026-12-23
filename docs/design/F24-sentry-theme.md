# F24 — Tema Sentry y tarjetas

> Sustituido por [F25](F25-gruvbox-theme.md): el tema Sentry ya no existe.

- **Alcance:** capa `tui/src/ui` y la opción `theme` de la configuración. El
  dominio, la persistencia, los atajos y el vault no cambian.
- **Sustituye** la dirección visual de [F23](F23-tui-redesign.md) («sin cajas
  por defecto»); su navegación y sus puntos de corte siguen vigentes.

## Motivo

Sin marcos, las secciones flotaban sobre un gris uniforme: costaba ver dónde
acababa cada una y sobraba espacio vacío en pantallas medianas y grandes.

## Paleta

| Token | Color | Uso |
|---|---|---|
| `bg` / `surface` / `elevated` | `#181225` / `#221a35` / `#362954` | fondo, barras y código, selección y modales |
| `fg` / `muted` / `faint` | `#f3effa` / `#b3a8c9` / `#8579a1` | texto principal, secundario y terciario |
| `primary` | `#a78bfa` | foco, selección y sección activa |
| `highlight` | `#ff55b0` | marca y dato destacado de un gráfico |
| `chart` | `#8b6cff` | barras y heatmap |
| `warning` | `#fdc03f` | avisos, dificultad media, favoritos |

Una prueba comprueba el contraste sobre los tres fondos: 7:1 para el texto
principal, 4,5:1 para el secundario y 3:1 para el terciario.

`theme` acepta `sentry` (predeterminado) y `gruvbox-dark`. Antes la opción
existía, pero no tenía efecto.

## Componentes

- `card`: marco redondeado con el título y los metadatos sobre el borde, que
  toma el color de acento con el foco. Sin sitio para un marco, se reduce a
  `section`.
- `panel`: el mismo marco con títulos ya compuestos (editor de Code Lab).
- `stat_row`: fila de métricas con cifra y contexto (Inicio y Estadísticas).
