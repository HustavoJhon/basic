# Vim

Vim es un editor modal muy eficiente una vez que dominas sus modos y movimientos.

## Modos básicos

- **Normal**: navegar y ejecutar comandos (`Esc`).
- **Insertar**: escribir texto (`i`, `a`, `o`).
- **Visual**: seleccionar texto (`v`, `V`, `Ctrl-v`).
- **Comando**: ejecutar órdenes (`:`).

## Comandos mínimos

```vim
:w        " guardar
:q        " salir
:wq       " guardar y salir
:q!       " salir sin guardar
/patron   " buscar
n / N     " siguiente/anterior coincidencia
dd        " borrar línea
yy        " copiar línea
p         " pegar
u         " deshacer
Ctrl-r    " rehacer
```

## La idea clave: verbo + objeto

Los comandos se combinan como una frase. Si aprendes las piezas, no hace falta
memorizar cada combinación.

| Verbo | Significa | | Objeto | Significa |
|---|---|---|---|---|
| `d` | borrar | | `w` | hasta la siguiente palabra |
| `c` | cambiar | | `iw` | la palabra entera |
| `y` | copiar | | `i"` | lo que hay entre comillas |
| `v` | seleccionar | | `ip` | el párrafo |

- `diw`: borra la palabra bajo el cursor.
- `ci"`: cambia el texto entre comillas.
- `y3w`: copia tres palabras.
- `.`: repite el último cambio.

## Movimientos

| Tecla | Va a |
|---|---|
| `h` `j` `k` `l` | izquierda, abajo, arriba, derecha |
| `w` / `b` | palabra siguiente / anterior |
| `0` / `$` | inicio / final de la línea |
| `gg` / `G` | inicio / final del archivo |
| `f,` | la siguiente coma de la línea |
| `%` | el paréntesis o la llave que le corresponde |

## Buscar y reemplazar

```vim
:%s/viejo/nuevo/g     " en todo el archivo
:%s/viejo/nuevo/gc    " pidiendo confirmación
```

## Archivos y ventanas

```vim
:e archivo     " abrir
:sp / :vsp     " dividir en horizontal / vertical
Ctrl-w w       " cambiar de ventana
```

## Configuración mínima

En `~/.vimrc`:

```vim
set number relativenumber
set expandtab shiftwidth=4 tabstop=4
set ignorecase smartcase incsearch
syntax on
```

## Plan de práctica

1. **Semana 1:** `vimtutor` y las teclas `hjkl`, `i`, `Esc`, `:wq`.
2. **Semana 2:** `w`, `b`, `f`, `dd`, `yy`, `p`.
3. **Semana 3:** verbo + objeto (`ciw`, `di"`) y el punto.
4. **Después:** macros (`qa`…`q`, `@a`) y ventanas.

## Recursos

- [OpenVim (tutorial interactivo)](https://openvim.com/)
- Ejecuta `vimtutor` en la terminal para una práctica guiada.
