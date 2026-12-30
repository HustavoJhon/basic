# Proyecto: un informe completo

Portada, índice, capítulos en archivos separados, figuras, tablas y bibliografía. Sirve de
plantilla para un trabajo de curso o una tesis.

```text
informe/
├── informe.tex          ← el que se compila
├── preambulo.tex
├── capitulos/
│   ├── introduccion.tex
│   └── resultados.tex
├── img/
└── fuentes.bib
```

## informe.tex

```text
\documentclass[11pt, a4paper, oneside]{report}
\input{preambulo}

\title{Consumo eléctrico de una casa}
\author{Ada Vega}
\date{Marzo de 2026}

\begin{document}

\maketitle
\begin{abstract}
  Se mide durante un mes el consumo de cinco aparatos.
\end{abstract}

\tableofcontents

\include{capitulos/introduccion}
\include{capitulos/resultados}

\appendix
\chapter{Datos completos}
Las medidas de cada día.

\bibliographystyle{plain}
\bibliography{fuentes}

\end{document}
```

## preambulo.tex

```text
\usepackage[spanish, es-tabla]{babel}
\usepackage[margin=2.5cm]{geometry}
\usepackage{microtype}
\usepackage{amsmath}
\usepackage{graphicx, booktabs}
\graphicspath{{img/}}
\usepackage[hidelinks]{hyperref}
```

`es-tabla` hace que ponga «Tabla» en lugar de «Cuadro».

## capitulos/introduccion.tex

```text
\chapter{Introducción}\label{cap:intro}
La nevera funciona todo el día, así que cabe esperar que sea lo que más
gasta~\cite{ejemplo2025}. Los resultados están en el capítulo~\ref{cap:resultados}.
```

## capitulos/resultados.tex

```text
\chapter{Resultados}\label{cap:resultados}
La energía es la potencia por el tiempo, $E = P\,t$.

\begin{table}[htbp]
  \centering
  \caption{Consumo medio al día}
  \label{tab:consumo}
  \begin{tabular}{lr}
    \toprule
    Aparato   & kWh \\
    \midrule
    Nevera    & 0,9 \\
    Televisor & 0,4 \\
    \bottomrule
  \end{tabular}
\end{table}

La tabla~\ref{tab:consumo} confirma lo previsto en el capítulo~\ref{cap:intro}.
```

## fuentes.bib

```text
@misc{ejemplo2025,
  author = {Vega, Ada},
  title  = {Apuntes de energía},
  year   = {2025}
}
```

## Dos formas de incluir

| Orden | Hace |
|---|---|
| `\input{x}` | copia el archivo ahí mismo; vale en cualquier sitio |
| `\include{x}` | empieza página y permite compilar solo una parte |

Con `\includeonly{capitulos/resultados}` en el preámbulo se compila solo ese capítulo y las
referencias a los demás siguen bien.

## Compilar

```text
latexmk -pdf -pvc informe.tex     recompila al guardar
tectonic informe.tex              una vez, y descarga los paquetes que falten
```

Añade a `.gitignore` lo que se genera: `*.aux`, `*.log`, `*.toc`, `*.out`, `*.bbl`, `*.blg`,
`*.fls`, `*.fdb_latexmk`.

## Antes de entregar

- Busca `??` y `[?]` en el PDF.
- Lee los avisos `Overfull \hbox`: hay texto que se sale del margen.
- Comprueba que cada figura y tabla se menciona en el texto.
- Lee el PDF entero, no el código.

## Ampliaciones

1. Una portada propia con el entorno `titlepage` y un logotipo.
2. Cambia BibTeX por `biblatex` con estilo APA.
3. Una gráfica de `pgfplots` que lea las medidas de un CSV.
4. Compílalo en [GitHub Actions](../../tools/github/actions.md) con cada cambio.
