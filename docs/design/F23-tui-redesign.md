# F23 — Rediseño visual completo de la TUI

- **Fecha:** 2026-11-29
- **Rama:** `dev`
- **Alcance:** capa `tui/src/ui` y el editor de Code Lab. El dominio, la
  persistencia y el vault no cambian. Solo se añaden consultas de lectura
  para el historial de Pomodoro y la última actividad de Code Lab.

## 1. Auditoría del diseño anterior

Capturas generadas con `cargo run --example snapshots` a 160×45, 120×35,
100×30, 80×24 y 66×22, con y sin datos sintéticos.

### Arquitectura

- `ui.rs` tenía 2.357 líneas: terminal, bucle de eventos, atajos, layout,
  estilos y once pantallas en el mismo archivo.
- Cada pantalla construía sus estilos a mano (`Style::default().fg(...)`
  repetido cientos de veces). No había componentes de lista, progreso,
  estado vacío ni ayuda reutilizables.

### Jerarquía visual

- Todo era una caja con borde y título naranja, también las tarjetas de
  estadísticas (una caja con fondo dentro de otra caja). El borde era el
  elemento más visible de la pantalla.
- El naranja se usaba en todos los títulos, así que no señalaba nada. Los
  colores de estado no seguían una convención (azul para «en curso» en un
  sitio y para «racha» en otro).
- El Dashboard dedicaba cinco filas a cuatro números y dejaba una lista
  casi vacía ocupando el 60 % de la pantalla.

### Distribución y responsive

- Los textos se cortaban a anchos fijos (`truncate(…, 34)`, `{:<40}`)
  aunque sobrara o faltara espacio.
- El heatmap dibujaba 53 semanas sin mirar el ancho: a 120 columnas se
  cortaba por la derecha y **no se veía el día de hoy**.
- Por debajo de 70×20 la aplicación se negaba a dibujar nada.

### Code Lab

- El enunciado mostraba la descripción en una línea truncada y ocultaba
  restricciones y pistas.
- No había panel de resultados: los casos y errores se mezclaban con el
  enunciado.
- La ayuda de teclas aparecía tres veces a la vez: barra del editor, línea
  bajo el editor y pie de pantalla.
- `Ctrl+V` sustituía el código del editor por la solución sin confirmar.

### Navegación

- Los dígitos significaban cosas distintas según la pantalla: secciones,
  dificultad, modos de aprendizaje, calificación o respuesta.
- La cabecera mezclaba pestañas y mensajes de estado, y los mensajes largos
  se cortaban.
- La ayuda era una lista plana de 30 atajos sin relación con la pantalla
  actual. No había búsqueda global ni confirmaciones.

## 2. Dirección visual

- **Sin cajas por defecto.** Las secciones se separan con espacio, un
  título en versalitas apagadas y, cuando hace falta, una línea fina. Solo
  los modales tienen borde.
- **Tres superficies.** Fondo `#282828`, superficie `#32302f` (barras y
  bloques de código) y elevado `#3c3836` (selección y modales).
- **El color informa.** Amarillo = foco y selección; verde = completado o
  correcto; rojo = error o fallo; azul = en curso o información; aqua =
  práctica y código; púrpura = repaso espaciado; gris = metadatos.
- **Tipografía con Unicode.** Puntos de estado `● ◐ ○ ↻`, barras `━`,
  bloques `▁▂▃▄▅▆▇█` y separadores `│ ─ ·`. Funciona sin Nerd Font.
- **Identidad.** Barra superior con la marca `◆ basic` y una barra de
  estado inferior estilo lualine: modo de pantalla a la izquierda, avisos
  en el centro y acciones contextuales a la derecha.

## 3. Navegación

| Tecla | Acción |
|---|---|
| `1`–`7` | Inicio, Explorar, Aprender, Repasar, Code Lab, Pomodoro, Stats |
| `H` / `L` | Sección anterior / siguiente |
| `Espacio` | Menú de acciones (estilo which-key) |
| `/` o `Ctrl+K` | Búsqueda global; en Explorar filtra la lista |
| `Tab` | Cambiar de panel dentro de la pantalla |
| `←` `→` / `h` `l` | Pestañas internas: modos, dificultad, notas/conceptos |
| `j` `k` `g` `G` `Enter` | Mover, ir al inicio o al final, abrir |
| `p` | Iniciar o pausar el Pomodoro desde cualquier pantalla |
| `?` | Ayuda de la pantalla actual |
| `Esc` / `q` | Volver / salir (pide confirmación si hay trabajo en curso) |

En Repasar, Conceptos y Lecciones los dígitos `1`–`4` califican o
responden; la barra inferior lo indica.

## 4. Puntos de corte

| Ancho | Experiencia |
|---|---|
| ≥ 150 | Completa: columnas laterales, índice del documento y paneles extra |
| ≥ 110 | Amplia: dos columnas |
| ≥ 90 | Compacta: dos columnas estrechas o una con detalles reducidos |
| ≥ 70 | Mínima: una columna |
| < 70 | Navegación simplificada y aviso en la barra de estado |
