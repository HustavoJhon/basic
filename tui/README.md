# BASIC TUI

Sistema personal de conocimiento y aprendizaje para la terminal.

Markdown es la fuente de verdad; SQLite es índice y estado complementario.
Las notas existentes nunca se reescriben automáticamente.

> Estado: **F2–F36 implementadas**. Incluye TUI con tema Gruvbox, indexado incremental,
> rutas de aprendizaje por tecnología, búsqueda, visor Markdown, creación de notas,
> Pomodoro, progreso con heatmap y repaso tipo SM-2. Code Lab añade el editor TUI
> reutilizable, los runners de JavaScript, TypeScript, Python, C#, C++, Rust, Java, HTML/CSS,
> SQL y Linux, lecciones con cuestionario, ejercicios con borradores e
> intentos, filtro por dificultad, repaso de conceptos, estadísticas propias,
> notas Markdown enlazadas, objetivos diarios y exportación del progreso. Una sección
> aparte permite practicar mecanografía, y la primera ruta de Aprender es un curso de inglés.

## Inicio rápido

```bash
cd tui
cargo build --release
./target/release/basic config init   # crea ~/.config/basic/config.toml
./target/release/basic index         # indexa el vault Markdown
./target/release/basic tui           # abre la interfaz
```

Edita `vault` en `~/.config/basic/config.toml` si el detectado no es el correcto.
Para comprobar la instalación sin abrir la TUI: `basic doctor --strict`.

## Requisitos

- Rust estable (edición 2024, MSRV 1.89).
- SQLite se compila embebido con `rusqlite` (`bundled`) e incluye FTS5; no hace
  falta instalarlo en el sistema.
- Opcional, para ejecutar ejercicios de Code Lab, lo que pida cada lenguaje:

  | Lenguaje | Herramienta |
  |---|---|
  | JavaScript | Node.js |
  | TypeScript | Node.js 24 o posterior y, para comprobar los tipos, `npm install -g typescript` |
  | Python | Python 3.11 o posterior |
  | C# | SDK de .NET 10 |
  | C++ | g++ 13 o clang++ 17, o posterior |
  | Rust | Rust 1.85 o posterior |
  | Java | JDK 25 o posterior |
  | HTML y CSS | Chromium, Chrome, Edge o Brave, versión 123 o posterior |
  | SQL | Ninguna: usa el SQLite incluido |
  | Linux | Bash 4.4 o posterior, en Linux o WSL |

## Instalación

```bash
cd tui
cargo build --release
cargo install --path .
```

El binario se llama `basic`.

## Comandos

```bash
basic tui                     # abre la interfaz de terminal
basic index                   # escanea el vault y actualiza el índice
basic index --json

basic search vim              # búsqueda difusa y de contenido
basic search --scope content prestamo
basic search --json --limit 10 ownership

basic stats                   # resumen y actividad
basic stats --json --days 30

basic new linux/atajos-vim    # crea una nota nueva (nunca sobrescribe)
basic new notas/idea --title "Idea" --no-index

basic review                  # repasos pendientes
basic review --json

basic route                   # rutas de aprendizaje y su progreso
basic route javascript        # módulos, lecciones y qué las documenta
basic route --missing         # lecciones sin explicación
basic route --json

basic code-lab seed           # puebla lecciones y ejercicios
basic code-lab seed --json
basic code-lab lessons        # lista las lecciones con cuestionario
basic code-lab lessons --json
basic code-lab stats           # progreso agregado de lecciones y ejercicios
basic code-lab stats --json
basic code-lab notes           # notas Markdown enlazadas con Code Lab
basic code-lab notes --json
basic code-lab export          # informe legible de progreso
basic code-lab export --format json
basic code-lab export --output ~/progreso.md

basic doctor                  # diagnóstico legible
basic doctor --json           # informe estructurado
basic doctor --strict         # los avisos también hacen fallar el comando
basic paths                   # rutas XDG resueltas
basic paths --json
basic config init             # crea ~/.config/basic/config.toml
basic config init --force     # reescribe y deja una copia .bak-*
basic config show             # configuración efectiva en TOML
basic config show --json
basic config path             # solo la ruta del archivo
```

En una terminal interactiva, ejecutar `basic` sin subcomando abre la TUI. En
scripts o CI imprime la ayuda para no bloquear. `basic --version` y
`basic --help` funcionan como en cualquier CLI de clap.

`search` acepta `--scope all|title|content|path|category|code`. La búsqueda de
contenido usa FTS5 (insensible a acentos); la de títulos, rutas y categorías usa
coincidencia difusa y ordena por relevancia.

## TUI

La interfaz usa Gruvbox Dark, con tres superficies, pocos bordes y un significado
por color: amarillo = foco, verde = completado, rojo = error, azul = en curso,
aqua = práctica, púrpura = repaso y naranja = aviso. Los glifos Unicode no
necesitan Nerd Font. Arriba, la barra de secciones; abajo, la barra de estado con
el modo actual, los avisos y las acciones de la pantalla. Detalles en
[`docs/design/F25-gruvbox-theme.md`](../docs/design/F25-gruvbox-theme.md).

### Navegación

| Tecla | Acción |
|---|---|
| `1`–`5` | Inicio, Aprender, Code Lab, Roadmap, Teclado |
| `H` / `L` | sección anterior / siguiente |
| `Espacio` | menú de acciones: repasos pendientes, documentos, Pomodoro, lección al azar… |
| `/` o `Ctrl+K` | búsqueda global de notas, lecciones, ejercicios y pantallas; en Aprender, filtra la pantalla |
| `Tab` | cambiar de panel dentro de la pantalla |
| `←` `→` / `h` `l` | pestañas internas: ruta/material, dificultad, notas/conceptos |
| `j` `k` `g` `G` `Enter` | mover, inicio, final, abrir |
| `p` | iniciar o pausar el Pomodoro desde cualquier pantalla |
| `n` | nueva nota (o nota enlazada en lecciones, conceptos y ejercicios) |
| `?` | ayuda de la pantalla actual |
| `Esc` / `q` | volver / salir (pide confirmación con un Pomodoro en marcha o cambios sin guardar) |

En los repasos y los cuestionarios los dígitos `1`–`4` califican o responden
(otra vez, difícil, bien, fácil); la barra inferior siempre lo indica.

### Por pantalla

| Pantalla | Teclas propias |
|---|---|
| Inicio | `j` `k` elige qué continuar y la tarjeta principal lo cuenta; `Enter` lo abre |
| Aprender | flechas mover, `Enter` entrar, `/` buscar, `o` orden, `f` favorita, `c` continuar, `x` practicar, `a` todos los documentos, `z` lección al azar |
| Tecnología | `←` `→` ruta/material, `Enter` abrir, `Tab` módulo, `c` continuar, `x` practicar, `F` fijar |
| Lección | `c` siguiente paso, `m` comprendida, `x` practicar, `r` repasar, `a` asociar documento, `[` `]` lección anterior/siguiente |
| Material | `/` buscar, `a` asociar a una lección, `s` estado, `d` nivel, `o` orden, `Tab` sección, `f` favorito, `c` continuar, `x` practicar |
| Todos los documentos | `Tab` categorías ↔ documentos, `/` filtrar |
| Lector | `[` `]` documento anterior/siguiente, `s` estado, `f` favorito, `e` editor externo, `m` comprendida, `l` su lección, `x` practicar, `a` asociar, `c` seguir (u origen de Code Lab), `d`/`u` media página |
| Repasar | `1`–`4` calificar, `Enter` leer la nota, `←` `→` notas/conceptos |
| Code Lab | `←` `→` dificultad, `Tab` / `Mayús+Tab` lenguaje, `x` quitar filtros, `Enter` abrir, `e` su lección, `t` su tecnología |
| Ejercicio | ver abajo |
| Cuestionario | `1`–`4` responder, `Enter` enviar, `Tab` contenido ↔ cuestionario, `c` su lección |
| Roadmap | `←` `→` mapas/tecnologías/actividad, `Enter` abrir su ruta, `t` Pomodoro; en Mapas: `[` `]` profesión, `c` continuar el paso |
| Pomodoro | `Espacio` iniciar/pausar, `s` saltar fase, `x` reiniciar (con confirmación) |
| Teclado | `Enter` empezar, `c` continuar con el siguiente, `t` cambiar de teclado; escribiendo: `Tab` reiniciar, `Ctrl+W` borrar palabra, `Esc` terminar |

### Ratón

| Gesto | Efecto |
|---|---|
| Clic en una sección, pestaña, tarjeta o pista de la barra inferior | la abre o la ejecuta |
| Clic en una fila | la elige; otro clic en ella la abre |
| Clic derecho | volver, como `Esc` |
| Rueda | recorre la lista o desplaza el texto bajo el puntero |
| Clic en el editor | lleva el cursor a esa celda |

En el cuestionario se pulsan las respuestas y, en los repasos, la calificación. Con el
ratón activo, para seleccionar texto con la terminal hay que mantener `Mayús`.
`mouse = false` en `[ui]` lo desactiva.

### Tamaños

| Ancho | Experiencia |
|---|---|
| ≥ 150 | completa: índice del documento, logotipos ampliados |
| ≥ 110 | amplia: dos columnas |
| ≥ 90 | compacta |
| ≥ 70 | mínima, una columna |
| < 70 | navegación simplificada y aviso en la barra de estado |
| < 40×12 | solo un aviso para ampliar la ventana |

El lector renderiza encabezados jerárquicos, listas con sangría, tablas
alineadas, citas y bloques de código con fondo y resaltado de sintaxis (C#,
Rust, JavaScript/TypeScript, PHP, Python, shell, SQL, JSON y lenguajes tipo C).
Las imágenes se muestran como marcadores.

Para revisar el diseño sin abrir la TUI, `cargo run --example snapshots --
DIR --demo` genera capturas HTML y texto de todas las pantallas a varios
tamaños sobre una copia de la base de datos.

### Crear y editar

`basic new` y `n` en la TUI crean un archivo con frontmatter opcional y se niegan
a escribir si la ruta ya existe. La ruta debe ser relativa al vault y no puede
salir de él (`..`, rutas absolutas). Para editar se abre el editor externo
configurado (`editor`); al volver, la nota se recarga y se reindexa la siguiente
vez que se solicite.

### Práctica en Code Lab

Pulsa `3` para abrir los ejercicios. Los dos filtros se combinan y también se eligen
con un clic: `←`/`→` recorre las dificultades y `Tab`/`Mayús+Tab` los lenguajes. La
cifra de cada opción dice cuántos ejercicios quedarían; `x` quita los filtros. Desde una lección, `x` muestra solo los suyos,
ordenados por dificultad. `Enter` abre el ejercicio en un pequeño IDE: enunciado a la
izquierda (descripción, ejemplos, restricciones, conceptos, pistas y casos de
prueba), editor con numeración y resaltado a la derecha y panel de salida
plegable abajo. En terminales estrechas los tres paneles se muestran como
pestañas.

El editor arranca en modo edición. `Esc` pasa a modo normal, donde `Tab`
cambia de panel, `j`/`k` desplazan, `i` vuelve a editar, `r` ejecuta, `s`
guarda, `o` pliega la salida, `h` muestra la siguiente pista, `v` la solución
(con confirmación), `c` sigue con la lección y `n` abre la nota enlazada; otro `Esc` vuelve al catálogo. En
ambos modos funcionan `F5` o `Ctrl+Enter` (ejecutar), `Ctrl+S` (guardar), `F6`
(salida), `Ctrl+V` y `Ctrl+N`. La salida muestra el veredicto, los tests
superados, el tiempo, los errores de compilación resumidos y cada caso visible
con lo esperado y lo obtenido; de los casos ocultos solo se muestra el
recuento.

En HTML y CSS la página se abre en un navegador sin ventana ni red, y cada caso es
una expresión que se evalúa en ella. Detalles en
[`docs/design/F29-new-lab-languages.md`](../docs/design/F29-new-lab-languages.md).

En SQL cada caso parte de una tienda de ejemplo nueva, en memoria; los casos ocultos cambian
sus datos. Un fallo se compara línea a línea con lo esperado. Detalles en
[`docs/design/F30-sql.md`](../docs/design/F30-sql.md).

En C++ se compila con analizadores: un acceso incorrecto a la memoria o una fuga hacen fallar
el caso aunque la salida sea correcta. En Linux cada caso prepara sus archivos en una carpeta
temporal, llama a tu script y comprueba lo que ha dejado hecho. Detalles en
[`docs/design/F31-cpp-linux.md`](../docs/design/F31-cpp-linux.md).

El código de un ejercicio se ejecuta **con tus permisos**, en una carpeta temporal pero sin
aislar: en Linux, revisa las rutas antes de ejecutar un `rm`.

Abrir un ejercicio no cuenta como intento. Cada ejecución registra un intento,
sus trazas por fase y el mejor resultado; el tiempo de Code Lab se acumula por
separado del Pomodoro.

### Mecanografía

Pulsa `5` para practicar: teclas de la guía a los símbolos, palabras, frases,
párrafos y código en Python, JavaScript, C# y terminal. Mientras escribes se ven la
velocidad, la precisión y qué dedo toca. Un ejercicio se supera con el 95 % de
precisión; las teclas en las que más fallas forman su propio ejercicio.

La pantalla señala el siguiente ejercicio (`c` lo empieza), pinta en un teclado las
teclas según lo que fallas y dibuja la velocidad de las últimas sesiones. Al terminar
se ve el ritmo por tramos, para saber dónde aflojas.

En inglés hay pruebas contrarreloj de 1, 2 y 3 minutos, con palabras o con párrafos,
que terminan solas y dicen cuántas palabras has escrito. También hay ejercicios sin
límite: 25, 60 o 120 palabras, palabras largas, vocabulario de programación, frases y
párrafos.

`t` elige el teclado. Con el inglés, que es el inicial, no hacen falta tildes: `n`
vale por `ñ` y `a` por `á`. Detalles en
[`docs/design/F28-typing-and-python-lab.md`](../docs/design/F28-typing-and-python-lab.md).

### Inglés

Es la primera ruta de Aprender (`2`): 85 lecciones explicadas en español,
entre ellas 16 de vocabulario por temas y 16 lecturas cortas con preguntas. En cada una, `x`
practica doce palabras y frases escribiéndolas, sin límite de tiempo. Primero se copian viendo la
traducción; después se traducen de memoria desde el español, y al fallar se descubre la letra.
Detalles en [`docs/design/F32-english.md`](../docs/design/F32-english.md).

### Rutas, repaso y progreso

En Aprender, cada tecnología tiene una ruta con módulos y lecciones numerados. Una
lección reúne los documentos del vault que la explican, sus ejercicios y un repaso
opcional; `c` lleva siempre al siguiente paso. Se completa cuando la explicación
está marcada como comprendida (`m`), el cuestionario superado y los ejercicios
fáciles resueltos: abrirla no la completa. Las lecciones sin documentos se muestran
como «sin contenido». Detalles en
[`docs/design/F27-learning-routes.md`](../docs/design/F27-learning-routes.md).

Para fijar la lección de un documento pulsa `a` o declárala en su frontmatter con
`lesson: javascript/const`.

Los conceptos de lecciones y ejercicios entran en la cola de repaso cuando se
empiezan a trabajar. `Espacio` `r` abre los repasos pendientes; `←` `→` cambia entre
notas y conceptos, y `1`–`4` califican con la misma curva SM-2. El tiempo de repaso
no se añade al Pomodoro.

Roadmap se abre en **Mapas**: qué aprender, y en qué orden, para trabajar de frontend,
backend, full stack, DevOps, datos, sistemas o blockchain. Cada paso enlaza con
módulos de las rutas y muestra tu avance; `c` abre la lección que toca. Lo que la
profesión pide y BASIC todavía no enseña aparece como «fuera de BASIC». Detalles en
[`docs/design/F33-career-maps.md`](../docs/design/F33-career-maps.md).

La pestaña de tecnologías muestra, por tecnología, módulos, lecciones, ejercicios, dominio, tiempo y
repasos. En su pestaña de actividad están el heatmap, las lecciones de Code Lab
completadas, los ejercicios resueltos, los intentos superados, los conceptos
pendientes, el tiempo acumulado en Code Lab y los objetivos del día. Los
objetivos se configuran en `config.toml`:

```toml
[code_lab]
daily_lessons = 1
daily_exercises = 2
```

`basic code-lab stats` ofrece el resumen para scripts y `basic code-lab export`
genera un informe Markdown o JSON con stats, objetivos y notas enlazadas. El
informe puede escribirse a un archivo con `--output`; se rechaza cualquier ruta
dentro del vault para no crear notas accidentalmente.

### Notas de Code Lab en el vault

En una lección o un concepto pulsa `n`; en un ejercicio, `Ctrl+N` o `n` en modo
normal. Se propone una ruta bajo `code-lab/` con una plantilla
que incluye el enunciado o el contenido de la lección, conceptos y pistas. La
nota se crea con el mismo frontmatter que `basic new`, se indexa y se guarda el
enlace en SQLite. Si ya existe un enlace, la misma tecla abre la nota en el
lector en vez de crear otra. Ninguna nota existente se sobrescribe.

`basic code-lab notes [--json]` lista los enlaces. El archivo Markdown sigue
siendo la fuente de verdad: borrar la nota no borra el enlace, y borrar el
enlace no toca el archivo.

Las notas incluyen un marcador oculto con su origen. En el lector, `c` vuelve a
la lección, al ejercicio o al concepto del que salió la nota; el marcador no se
dibuja. Las plantillas son declarativas por lenguaje: C# usa bloques `csharp` y
una genérica cubre cualquier lenguaje futuro.

### Códigos de salida

| Código | Significado |
|---:|---|
| 0 | Correcto (puede haber avisos si no se usa `--strict`) |
| 1 | Fallo de diagnóstico o error de operación |
| 2 | Uso inválido del CLI |

`doctor` no modifica el vault ni abre la base real en escritura: valida el
esquema en una conexión SQLite en memoria y, si la base existe, la abre en modo
lectura. Para comprobar permisos puede crear los directorios de datos y estado
si no existen y escribe en ellos archivos efímeros de prueba.

Con `--strict`, el informe indica explícitamente `Estado: fallo por avisos
(--strict)` cuando el código de salida es 1 por ese motivo.

## Rutas XDG

| Dato | Ruta |
|---|---|
| Configuración | `~/.config/basic/config.toml` |
| Base de datos | `~/.local/share/basic/basic.db` |
| Logs | `~/.local/state/basic/basic.log` |

La base de datos vive fuera del vault para no interferir con Obsidian Sync.

Variables de entorno útiles para pruebas o instalaciones no estándar:

| Variable | Efecto |
|---|---|
| `BASIC_CONFIG` | Ruta completa del archivo de configuración |
| `BASIC_CONFIG_DIR` | Directorio de configuración |
| `BASIC_DATA_DIR` | Directorio de datos |
| `BASIC_STATE_DIR` | Directorio de estado y logs |
| `BASIC_DB` | Ruta completa de la base de datos |
| `BASIC_VAULT` | Vault por defecto si no hay configuración |
| `RUST_LOG` | Nivel y filtros de logging (`debug`, `basic=trace`...) |

## Configuración

`basic config init` genera un archivo completo y comentado en la cabecera:

```toml
vault = "/home/usuario/Github/usuario/basic"
database = "/home/usuario/.local/share/basic/basic.db"
editor = "nvim"
link_style = "markdown"
frontmatter = true

[scan]
exclude = [".git", ".obsidian", ".trash", "tui", "target", "node_modules"]
follow_symlinks = false

[pomodoro]
focus_minutes = 25
short_break_minutes = 5
long_break_minutes = 15
long_break_every = 4
auto_start_next = false

[code_lab]
daily_lessons = 1
daily_exercises = 2

[technologies.paths]             # solo para corregir la detección
"notas/idea.md" = ["rust"]

[ui]
theme = "gruvbox-dark"
icons = "ascii"
mouse = true
week_starts_on = "monday"
```

Notas sobre la configuración:

- Si no indicas `vault` ni `BASIC_VAULT`, se usa la raíz de Obsidian más cercana
  (subiendo hasta encontrar `.obsidian`) o el directorio actual. Así
  `basic config init` funciona desde cualquier subdirectorio del vault.
- `vault` y `database` deben ser rutas absolutas. `~` se expande al inicio del
  usuario.
- Los campos desconocidos se rechazan para detectar erratas.
- `basic config init --force` guarda una copia `config.toml.bak-<fecha>` antes de
  escribir. Si la configuración anterior es válida conserva sus valores, así que
  ejecutarlo desde otro directorio no cambia el vault configurado. Si no se
  puede leer o validar, se generan los valores por defecto.
- `scan.exclude` contiene **prefijos relativos al vault**, no globs. Excluir
  `tui` excluye todo su subárbol. `.git` y `.obsidian` se ignoran siempre.
- `frontmatter` solo se aplica a notas nuevas; las existentes nunca se
  reescriben automáticamente. `link_style` queda reservado para generación de
  enlaces.
- `ui.theme` acepta `gruvbox-dark`. Con otro valor BASIC arranca con ese mismo
  tema, y la barra de estado y `doctor` avisan. La clave antigua `theme`, fuera de
  `[ui]`, se acepta pero no tiene efecto.
- Los tiempos de Pomodoro y `auto_start_next` se aplican en la TUI. Si la
  aplicación se cierra a mitad de una sesión, `pomodoro_runtime` permite saber
  que quedó una sesión abierta.
- `code_lab.daily_lessons` y `code_lab.daily_exercises` fijan los objetivos
  diarios que aparecen en estadísticas. `doctor` valida los rangos (0–20 y
  0–50). El bloque es opcional: los archivos de configuración antiguos siguen
  siendo válidos.

## Logging

Los logs van a `~/.local/state/basic/basic.log`, nunca a stdout, para no romper
`--json`. Al arrancar, si el archivo supera 10 MiB se rota a `basic.log.1`
(se conserva una sola generación). `RUST_LOG` tiene prioridad sobre el filtro por
defecto `basic=info,warn`.

## Base de datos

- SQLite con `journal_mode = WAL`, `foreign_keys = ON` y `busy_timeout` de 5 s.
- Migraciones embebidas en el binario y versionadas con `PRAGMA user_version`.
- FTS5 con tokenizador `unicode61 remove_diacritics 2`, de modo que `prestamo`
  encuentra `préstamo`.
- La migración inicial crea el catálogo, etiquetas, enlaces, estado de
  aprendizaje, Pomodoro, eventos y actividad diaria.
- El índice es incremental por hash SHA-256 y tamaño/mtime; los archivos
  borrados se marcan como ausentes en lugar de eliminarse del historial.
- Si se borra la base, el catálogo se reconstruye escaneando el vault. `basic
  index` y la primera ejecución de la TUI lo hacen automáticamente.
- El indexador ignora `.git`, `.obsidian`, `.trash`, `tui`, `target` y
  `node_modules` (prefijos configurables en `scan.exclude`).
- `doctor` marca como omitida la comprobación de la base cuando aún no existe;
  así `--strict` no falla por algo que se crea al primer uso.
- El repaso usa un SM-2 simplificado y determinista: `otra vez` reinicia el
  intervalo, `difícil` crece poco, `bien` y `fácil` alargan el intervalo.
- La actividad diaria alimenta el heatmap y la racha. Solo las sesiones de
  Pomodoro de concentración completadas suman tiempo de estudio.

## Obsidian

`tui/` está excluido en `.obsidian/app.json` mediante `userIgnoreFilters` y
también en `scan.exclude`. `basic doctor` avisa si la exclusión desaparece, por
ejemplo tras reinstalar o sincronizar el vault.

Para excluirlo manualmente: **Ajustes → Archivos y enlaces → Archivos
excluidos → `tui/`**.

## Calidad

```bash
cd tui
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

CI ejecuta exactamente esas comprobaciones en `.github/workflows/ci.yml`.

La auditoría, la arquitectura y la hoja de ruta están en
[`../docs/design/F0-audit.md`](../docs/design/F0-audit.md).

## Fases implementadas

| Fase | Alcance |
|---|---|
| F0 | Auditoría y arquitectura |
| F1 | Paquete Rust, XDG, logging, CLI, `doctor`, migraciones, CI |
| F2 | TUI Ratatui con tema Gruvbox y dashboard |
| F3 | Escáner e indexador incremental con FTS5 |
| F4 | Explorador y búsqueda difusa/de contenido |
| F5 | Visor Markdown con tablas, listas, código y citas |
| F6 | Creación segura de notas y edición externa |
| F7 | Learning Mode por modos |
| F8 | Pomodoro con fases, ciclos y persistencia |
| F9 | Estadísticas, actividad diaria y heatmap |
| F10 | Repaso con SM-2 simplificado |
| F11 | Pruebas de integración, documentación y hardening final |
| F12 | Auditoría y estabilización de F2–F11 |
| F13 | Dominio de Code Lab y esquema v2 |
| F14 | Editor TUI reutilizable |
| F15 | Runner síncrono de C# con projects temporales |
| F16 | Catálogo declarativo, lecciones y seed idempotente |
| F17 | Borradores, intentos y código por intento (esquema v4) |
| F18 | Ejercicios verificados con SDK y filtro por dificultad |
| F19 | Conceptos, repaso SM-2 y estadísticas de Code Lab |
| F20 | Enlaces a notas Markdown del vault (esquema v5) |
| F21 | Marcador de origen en la nota y plantillas por lenguaje |
| F22 | Objetivos diarios y exportación del progreso |
| F23 | Rediseño visual completo de la TUI |
| F24 | Tema Sentry, tarjetas y selección de tema |
| F25 | Sistema de temas Gruvbox y resaltado de código |
| F26 | Biblioteca visual de tecnologías (esquema v6) |
| F27 | Rutas de aprendizaje y Code Lab integrado, con JavaScript (esquema v7) |
| F28 | Python en Code Lab y sección de mecanografía (esquema v8) |
| F29 | TypeScript, Rust, Java y HTML/CSS en Code Lab |
| F30 | SQL: ruta de 38 lecciones, conceptos y ejercicios |
| F31 | C++ (41 lecciones) y Linux (45), con conceptos y ejercicios |
| F32 | Inglés (85 lecciones), con vocabulario, lecturas, cuestionarios y frases para copiar y traducir |
| F33 | Mapas de carrera en Roadmap: qué aprender para cada profesión |
| F34 | Ratón: clic y rueda en toda la aplicación |
| F35 | Aprender con ficha de la tecnología y 83 lecciones nuevas en ocho tecnologías |
| F36 | Teclado con mapa de fallos, evolución, ritmo y ejercicio recomendado |

La auditoría inicial y el detalle de cada fase están en
[`../docs/design/`](../docs/design/).

Pendiente para una fase posterior: renderizado real de imágenes.

## Arquitectura

```text
src/
├── main.rs            # composition root y despacho CLI
├── cli.rs             # comandos clap
├── lib.rs             # biblioteca compartida con las pruebas
├── config.rs          # configuración XDG y validación
├── doctor.rs          # diagnósticos legibles y JSON
├── paths.rs           # rutas XDG y expansión de ~
├── logging.rs         # archivo rotado, nunca stdout
├── domain.rs          # modelos, SM-2, actividad y formato
├── error.rs           # errores tipados
├── app.rs             # estado, acciones y prompts (sin Ratatui)
├── app/               # catálogo de tecnologías y estudio de lecciones
├── ui/                # pantallas Ratatui, atajos, Markdown y tema Gruvbox
├── infra/
│   ├── markdown.rs    # metadatos, etiquetas, enlaces y excerpt
│   ├── index.rs       # escaneo, upsert, FTS, tags y enlaces
│   ├── catalog.rs     # consultas, búsqueda, estadísticas y repaso
│   ├── notes.rs       # creación de notas con frontmatter
│   ├── sqlite.rs      # apertura, migraciones y conexión
│   └── fs.rs          # escritura atómica
├── technology/        # registro, clasificación y biblioteca
├── route/             # planes de estudio, estado de las lecciones y enlaces
└── code_lab/
    ├── domain.rs      # catálogo, progreso, notas y plantillas
    ├── app.rs         # servicios: seed, lecciones, intentos, repaso, informe
    ├── infra.rs       # SQL de Code Lab y acceso a SQLite
    └── ui/            # editor y pantallas específicas del laboratorio
```

Markdown es la fuente de verdad. `app`, `infra` y `code_lab` no dependen de
Ratatui; `ui` solo presenta y traduce eventos. Esto mantiene la lógica de
repaso, Pomodoro, indexado y progreso comprobable sin terminal.
