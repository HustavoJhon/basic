# F25 — Sistema de temas Gruvbox

- **Alcance:** capa `tui/src/ui`, editor de Code Lab y la opción `[ui] theme`.
- **Sustituye** la paleta y las cajas de [F24](F24-sentry-theme.md). Recupera la
  dirección minimalista de [F23](F23-tui-redesign.md) y conserva sus atajos y
  puntos de corte.

## Capas

1. `ui/palette.rs`: las paletas oficiales, con sus nombres originales. Es el único
   archivo de la interfaz con valores RGB.
2. `ui/theme.rs`: da un significado a cada color (`Theme` y `SyntaxColors`).
3. Pantallas: solo usan significados, nunca colores concretos.

## Significados

| Token | Gruvbox | Uso |
|---|---|---|
| `bg` | `bg0` | fondo |
| `surface` | `bg0_h` | barras, métricas y bloques de código |
| `elevated` | `bg1` | selección y modales |
| `primary` | `yellow` | foco y selección |
| `green` | `green` | completado y actividad |
| `red` | `red` | errores |
| `blue` | `blue` | en curso (lecciones, Pomodoro, ejecución) y enlaces |
| `aqua` | `aqua` | práctica y código en línea |
| `purple` | `purple` | repasos |
| `warning` | `orange` | avisos, dificultad media, favoritos, títulos y marca |

## Código

El lector y el editor comparten el resaltado, con la asignación habitual de
Gruvbox. Dentro del código los colores indican el tipo de token, no un estado.

| Token | Color | Token | Color |
|---|---|---|---|
| palabra clave | rojo | tipo | amarillo |
| cadena | verde | variable | azul |
| número | púrpura | operador | naranja |
| función | aqua | comentario | gris, cursiva |

- C#: cadenas interpoladas, textuales y de tres comillas, tipos integrados y
  directivas.
- Editor: fondo propio para la línea actual, la selección y las líneas con error
  de compilación. La marca de error desaparece al editar.
- Es un resaltado léxico: no conoce los tipos reales del programa.

## Configuración

```toml
[ui]
theme = "gruvbox-dark"
```

- Un nombre no disponible no impide arrancar: se usa `gruvbox-dark`, y tanto la
  barra de estado como `basic doctor` avisan.
- La clave antigua `theme`, fuera de `[ui]`, se acepta y se ignora. No se vuelve a
  escribir.

## Gruvbox Light

La paleta y el tema existen y pasan las pruebas de contraste del texto principal y
secundario, pero no se ofrecen todavía. Para activarlo hay que añadir
`gruvbox-light` a `config::THEMES` y a `ThemeName::from_config`, y revisar todas
las pantallas.

## Verificación

- Pruebas: paleta oficial, contraste, colores sin repetir, sustitución segura del
  tema y resaltado que nunca altera el texto.
- Capturas de todas las pantallas entre 160×45 y 66×22.
