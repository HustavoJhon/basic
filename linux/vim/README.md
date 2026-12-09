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

## Recursos

- [OpenVim (tutorial interactivo)](https://openvim.com/)
- Ejecuta `vimtutor` en la terminal para una práctica guiada.
