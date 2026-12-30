# Órdenes propias y paquetes

Si escribes lo mismo tres veces, crea una orden. Si mañana cambia el formato, se cambia en un sitio.

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath, amssymb, xcolor}

\newcommand{\R}{\mathbb{R}}
\newcommand{\norma}[1]{\left\lVert #1 \right\rVert}
\newcommand{\aviso}[2][red]{\textcolor{#1}{\textbf{#2}}}
\DeclareMathOperator{\traza}{tr}

\newenvironment{nota}
  {\begin{quote}\small\textbf{Nota.} }
  {\end{quote}}

\begin{document}
Sea $x \in \R^n$ con $\norma{x} = 1$, y $\traza(A) = 0$.

\aviso{Importante}: revisa los datos. \aviso[blue]{Opcional}: añade un gráfico.

\begin{nota}
  Este texto usa un entorno propio.
\end{nota}
\end{document}
```

| Parte | Significa |
|---|---|
| `[1]`, `[2]` | cuántos argumentos recibe |
| `#1`, `#2` | dónde se colocan |
| `[red]` tras el número | el primero es opcional y vale `red` |

`\newcommand` falla si ya existe; `\renewcommand` la cambia a propósito.

## Nombra el significado

`\newcommand{\producto}[1]{\textsc{#1}}` es mejor que `\newcommand{\versalitas}…`: dice qué es, y
el aspecto se puede cambiar sin que el nombre mienta.

## Paquetes que usarás a menudo

| Paquete | Para |
|---|---|
| `geometry` | márgenes: `\usepackage[margin=2.5cm]{geometry}` |
| `babel` | idioma, partición de palabras y títulos |
| `amsmath` | fórmulas |
| `graphicx`, `booktabs` | imágenes y tablas |
| `siunitx` | números con unidades: `\qty{9.8}{\m\per\s\squared}` |
| `enumitem` | ajustar las listas |
| `microtype` | mejor espaciado, sin hacer nada más |
| `hyperref` | enlaces |

`texdoc nombre` abre el manual de cualquiera. También están en ctan.org.

## Un archivo de estilo

Cuando el preámbulo crece, se saca a `estilo.sty` y se carga con `\usepackage{estilo}`:

```text
\ProvidesPackage{estilo}
\RequirePackage{amsmath, booktabs}
\newcommand{\R}{\mathbb{R}}
```

## Error común

Copiar de internet un preámbulo de cien líneas. Los paquetes chocan entre sí y nadie sabe cuál
sobra. Empieza con cuatro y añade uno cuando lo necesites.

Sigue con los [diagramas](tikz.md).
