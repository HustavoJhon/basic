# Diagramas con TikZ

TikZ dibuja a partir de órdenes. Los diagramas usan la misma letra que el documento, no se pixelan
y se corrigen cambiando un número.

```latex
\documentclass{article}
\usepackage{tikz}
\begin{document}
\begin{tikzpicture}
  \draw[->] (0,0) -- (4,0) node[right] {$x$};
  \draw[->] (0,0) -- (0,3) node[above] {$y$};
  \draw[thick, blue] (0,0) -- (3,2);
  \fill[red] (3,2) circle (2pt) node[above right] {$P$};
  \draw[dashed] (3,0) node[below] {3} -- (3,2) -- (0,2) node[left] {2};
\end{tikzpicture}
\end{document}
```

Las coordenadas van en centímetros. `--` traza una recta y `node` escribe un texto. **Cada orden
termina en punto y coma**: olvidarlo es el fallo más frecuente.

## Cajas y flechas

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{tikz}
\usetikzlibrary{arrows.meta, positioning, babel}
\begin{document}
\begin{tikzpicture}[
  caja/.style = {draw, rounded corners, fill=blue!10, minimum height=9mm, minimum width=22mm},
  flecha/.style = {-Stealth, thick},
  node distance = 12mm and 22mm,
]
  \node[caja] (web) {Web};
  \node[caja, right=of web] (api) {API};
  \node[caja, right=of api] (bd) {Base de datos};
  \node[caja, below=of api, fill=orange!20] (cola) {Cola};

  \draw[flecha] (web) -- node[above] {JSON} (api);
  \draw[flecha] (api) -- node[above] {SQL} (bd);
  \draw[flecha] (api) -- (cola);
\end{tikzpicture}
\end{document}
```

- `right=of web` coloca respecto a otra caja. Así no hay que calcular coordenadas.
- Los estilos (`caja`, `flecha`) cambian todo el dibujo desde un sitio.
- Con `babel` en español hace falta la biblioteca `babel` de TikZ: el español cambia el significado
  de `<` y `>`.

## Gráficas de datos

```latex
\documentclass{article}
\usepackage{pgfplots}
\pgfplotsset{compat=1.18}
\begin{document}
\begin{tikzpicture}
  \begin{axis}[
    xlabel = {Usuarios},
    ylabel = {Tiempo (ms)},
    legend pos = north west,
    grid = major,
  ]
    \addplot coordinates {(10,40) (50,55) (100,90) (200,210)};
    \addlegendentry{Medido}
    \addplot[domain=10:200, dashed] {0.9*x + 25};
    \addlegendentry{Previsto}
  \end{axis}
\end{tikzpicture}
\end{document}
```

`\addplot table[col sep=comma] {datos.csv};` lee los puntos de un archivo.

## Repetir

`\foreach \i in {0,...,4} \draw (\i,0) circle (3mm);` dibuja cinco círculos.

## Error común

Dibujar en TikZ algo que se hace en un minuto con otra herramienta. Compensa si tiene fórmulas, se
repite o va a cambiar. Si no, exporta un PDF y usa [`\includegraphics`](figuras.md).

Sigue con las [presentaciones](beamer.md).
