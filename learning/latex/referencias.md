# Referencias cruzadas y enlaces

Nunca escribas «ver sección 3» a mano: al añadir una sección, el número miente. Se pone una etiqueta
y LaTeX escribe el número.

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath}
\usepackage[hidelinks]{hyperref}
\usepackage[spanish]{cleveref}
\begin{document}
\tableofcontents

\section{Método}\label{sec:metodo}
Medimos el tiempo de cada prueba y aplicamos
\begin{equation}\label{eq:media}
  \bar{x} = \frac{1}{n}\sum_{i=1}^{n} x_i .
\end{equation}

\section{Resultados}
Como se explica en la sección~\ref{sec:metodo}, página~\pageref{sec:metodo}, usamos la
media~\eqref{eq:media}. Con \texttt{cleveref} basta \cref{sec:metodo}.

El código está en \url{https://example.com} y hay más en \href{https://example.com}{esta web}.
Se probó en un solo equipo.\footnote{Las cifras cambiarán en otro.}
\end{document}
```

| Orden | Escribe |
|---|---|
| `\ref{x}` | el número |
| `\eqref{x}` | el número entre paréntesis, para ecuaciones |
| `\pageref{x}` | la página |
| `\cref{x}` | el tipo y el número: «sección 1» |
| `\nameref{x}` | el título |

## Prefijos

`sec:`, `fig:`, `tab:`, `eq:` no son obligatorios, pero ayudan a encontrar etiquetas y a no
repetirlas.

## Por qué salen ??

LaTeX lee el documento una sola vez de arriba abajo. En la primera pasada apunta los números en un
archivo `.aux` y en la segunda los usa. `??` significa que falta una pasada o que la etiqueta no
existe. `latexmk` y `tectonic` repiten las veces necesarias.

## hyperref

Convierte referencias, citas e índice en enlaces y añade marcadores al PDF. Se carga **casi al
final** del preámbulo, con `cleveref` detrás. `hidelinks` quita los recuadros de colores.

## Índices

`\tableofcontents`, `\listoffigures` y `\listoftables` se construyen solos. Una sección con
asterisco, `\section*{Prólogo}`, no lleva número ni aparece; para añadirla:
`\addcontentsline{toc}{section}{Prólogo}`.

Si un título es largo, `\section[Corto]{El título completo}` usa el corto en el índice.

## Error común

Dos etiquetas iguales, por copiar y pegar una figura. LaTeX solo avisa en el registro
(`multiply defined`) y la referencia apunta a la última.

Sigue con la [bibliografía](bibliografia.md).
