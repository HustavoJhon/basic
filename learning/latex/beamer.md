# Presentaciones con Beamer

Beamer es una clase de documento en la que cada `frame` es una diapositiva.

```latex
\documentclass[aspectratio=169]{beamer}
\usepackage[spanish]{babel}
\usetheme{Madrid}

\title{Buscar más rápido}
\author{Ada Vega}
\institute{Taller de datos}
\date{12 de marzo de 2026}

\begin{document}

\begin{frame}
  \titlepage
\end{frame}

\begin{frame}{Contenido}
  \tableofcontents
\end{frame}

\section{El problema}

\begin{frame}{La búsqueda tarda demasiado}
  \begin{itemize}
    \item<1-> 2 millones de productos
    \item<2-> 4 segundos por consulta
    \item<3-> \alert{La mitad de la gente se va}
  \end{itemize}
\end{frame}

\section{La solución}

\begin{frame}{Un índice}
  \begin{columns}
    \begin{column}{0.5\textwidth}
      \begin{block}{Antes}
        Recorrer toda la tabla
      \end{block}
    \end{column}
    \begin{column}{0.5\textwidth}
      \begin{exampleblock}{Después}
        Ir directo: $O(\log n)$
      \end{exampleblock}
    \end{column}
  \end{columns}
\end{frame}

\begin{frame}[fragile]{El código}
\begin{verbatim}
CREATE INDEX por_nombre
ON productos (nombre);
\end{verbatim}
\end{frame}

\end{document}
```

## Mostrar poco a poco

| Escribo | Aparece |
|---|---|
| `\item<2->` | desde el paso 2 |
| `\item<2>` | solo en el 2 |
| `\pause` | lo que sigue, en el paso siguiente |
| `\only<1>{…}` | en el 1, sin reservar el hueco |

Cada paso es una página del PDF. Para el que se reparte, la opción `handout` de la clase los junta.

## Diapositivas con código

Un `frame` con `verbatim` o `listings` necesita **`[fragile]`**. Sin él da errores que no hablan
de la causa. `\end{frame}` debe ir solo en su línea.

## Aspecto

`\usetheme{…}` cambia la forma y `\usecolortheme{…}`, los colores.
`\setbeamertemplate{navigation symbols}{}` quita los botoncitos de abajo a la derecha.

## Que ayude a quien escucha

- Una idea por diapositiva, y que el título sea la idea: «La búsqueda tarda demasiado», no
  «Problema».
- Pocas palabras: nadie lee y escucha a la vez.
- Una fórmula o un gráfico, explicado con calma, mejor que tres deprisa.

## Error común

Pegar párrafos del informe. Si alguien necesita el detalle, dale el informe.

Sigue con el [informe completo](informe.md).
