# Tablas

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{booktabs}
\begin{document}

La tabla~\ref{tab:ventas} resume el trimestre.

\begin{table}[htbp]
  \centering
  \caption{Ventas por mes}
  \label{tab:ventas}
  \begin{tabular}{lrr}
    \toprule
    Mes     & Unidades & Ingresos (€) \\
    \midrule
    Enero   & 120      & 2400 \\
    Febrero & 95       & 1900 \\
    Marzo   & 143      & 2860 \\
    \midrule
    Total   & 358      & 7160 \\
    \bottomrule
  \end{tabular}
\end{table}

\end{document}
```

Hay **dos piezas** distintas:

- `tabular` es la rejilla. `{lrr}` son las columnas: izquierda, derecha, derecha (`c`, centrada).
  `&` separa celdas y `\\` acaba la fila.
- `table` es la caja flotante, con título, número y sitio decidido por LaTeX.

El título de una tabla va **encima**; el de una figura, debajo.

## Que se lea bien

`booktabs` da tres líneas con el grosor y el espacio justos. Con ellas sobran las verticales y las
de cada fila. Los números van a la derecha y las unidades, en la cabecera.

## Texto largo

Una celda normal no parte el texto. `p{5cm}` fija el ancho; `X`, del paquete `tabularx`, reparte
lo que quede:

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{booktabs, tabularx}
\begin{document}
\begin{tabularx}{\linewidth}{lX}
  \toprule
  Orden & Qué hace \\
  \midrule
  \texttt{git fetch} & Descarga los cambios del remoto sin tocar tus archivos, para que puedas
                       revisarlos antes de unirlos. \\
  \texttt{git pull}  & Los descarga y además los une a tu rama. \\
  \bottomrule
\end{tabularx}
\end{document}
```

## Unir celdas

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{booktabs, multirow}
\begin{document}
\begin{tabular}{llrr}
  \toprule
  & & \multicolumn{2}{c}{Notas} \\
  \cmidrule(l){3-4}
  Grupo & Alumno & Teoría & Práctica \\
  \midrule
  \multirow{2}{*}{A} & Ana  & 8 & 9 \\
                     & Luis & 6 & 7 \\
  \bottomrule
\end{tabular}
\end{document}
```

`\multicolumn{columnas}{alineación}{texto}` y `\multirow{filas}{*}{texto}`.

## Tablas grandes

`longtable` se parte entre páginas y repite la cabecera. Si es ancha, mejor quita columnas o
gírala con `sidewaystable` (paquete `rotating`) que encogerla con `\resizebox`, que deja una letra
diminuta y distinta al resto.

## Errores comunes

- `Extra alignment tab`: hay más `&` que columnas.
- `Misplaced \noalign`: falta `\\` antes de una línea horizontal.
- Copiar una tabla larga a mano. `pgfplotstable` o `csvsimple` la leen de un CSV.

Sigue con las [figuras](figuras.md).
