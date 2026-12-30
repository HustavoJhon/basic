# Texto y formato en LaTeX

En LaTeX dices **qué es** cada cosa y la clase decide cómo se ve. Aun así hay que conocer unas
cuantas reglas de escritura.

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\begin{document}

Una línea en blanco separa párrafos.
Un salto de línea normal no hace nada.

Texto en \textbf{negrita}, \emph{enfatizado} y \texttt{código}.
Las comillas se escriben «así» o ``así''.

Cuesta 20\,\% menos: 15\,€ \& gastos de envío.

\begin{center}
  \Large Un texto centrado y grande
\end{center}

\begin{quote}
  Una cita larga, con márgenes a los lados.
\end{quote}

\end{document}
```

## Caracteres reservados

| Quiero | Escribo | Por qué |
|---|---|---|
| % | `\%` | empieza un comentario |
| & | `\&` | separa columnas |
| $ | `\$` | abre las matemáticas |
| # | `\#` | parámetros de órdenes |
| _ | `\_` | subíndice |
| { } | `\{` `\}` | agrupan |
| \ | `\textbackslash` | empieza una orden |

Un `%` sin barra hace **desaparecer** el resto de la línea sin dar ningún error.

## emph, no cursiva

`\emph` marca énfasis: dentro de un texto en cursiva sale en redonda. `\textit` es cursiva y ya.
Usa la que diga lo que quieres decir.

## Espacios

- Varios espacios seguidos cuentan como uno.
- `~` es un espacio que no se parte: `figura~3`, `Dr.~Vega`.
- `\,` es un espacio fino, para unidades: `5\,kg`.
- Tras una orden sin llaves, LaTeX se come el espacio: escribe `\LaTeX{} es` y no `\LaTeX es`.

## Guiones

`-` une palabras, `--` indica intervalos (págs. 10--20) y `---` es la raya de los incisos.

## Código

```latex
\documentclass{article}
\begin{document}
La orden \verb|git log --oneline| resume el historial.

\begin{verbatim}
for i in range(3):
    print(i)
\end{verbatim}
\end{document}
```

Dentro de `verbatim` nada tiene significado especial. Para colores y números de línea existe el
paquete `listings`.

## Error común

Forzar saltos con `\\` y `\vspace` para que quede como en un procesador de textos. Un párrafo nuevo
es una línea en blanco; si el espacio no te gusta, se cambia una vez en el preámbulo.

Sigue con las [fórmulas](matematicas.md).
