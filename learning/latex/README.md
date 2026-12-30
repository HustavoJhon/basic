# LaTeX

## 1.1 ¿Qué es TeX?

TeX es un sistema de composición de documentos de alta calidad, orientado especialmente a la creación de documentos científicos y técnicos que incluyen fórmulas matemáticas. Fue creado por Donald Knuth en 1978.

A diferencia de un procesador de textos como Microsoft Word, TeX no es una aplicación sino un lenguaje que requiere compilar el código fuente para obtener el documento final. Esto permite separar el contenido y la estructura del documento de su formato: el usuario se centra en el contenido y TeX se encarga de la composición.

TeX incorpora un lenguaje de marcado para estructurar y formatear texto. Por ejemplo, para poner una palabra en negrita se escribe `{\bf palabra}` en el código fuente y luego se compila para obtener el documento final.

## 1.2 ¿Qué es LaTeX?

LaTeX es un conjunto de macros sobre TeX que facilita la escritura de documentos complejos. Tanto TeX como LaTeX son proyectos de código abierto.

Una de sus ventajas es el ecosistema de paquetes disponibles en [CTAN](https://ctan.org/) para generar distintos tipos de documentos.

## 1.3 Instalación

Distribuciones comunes:

- **TeX Live**: Windows, macOS y Linux.
- **MiKTeX**: Windows, macOS y Linux.
- **MacTeX**: macOS.

Editores recomendados:

- **TeXstudio** / **Texmaker**: editores especializados con asistentes y vista previa.
- **VS Code**: con extensión de LaTeX (por ejemplo, LaTeX Workshop).
- **Vim/Emacs**: con plugins para LaTeX.
- **Overleaf**: editor en línea, sin instalación local.

## 1.4 Hola LaTeX

Crea un archivo `main.tex` con este contenido:

```tex
\documentclass{article}
\usepackage[spanish]{babel}
\begin{document}
Hola \LaTeX
\end{document}
```

## 1.5 Compilación

Compiladores habituales:

- `pdflatex`: genera PDF directamente (el más usado).
- `xelatex`: soporta Unicode y fuentes modernas.
- `latex`: genera DVI (formato histórico).

Ejemplo:

```bash
pdflatex main.tex
```

> Si el documento incluye referencias cruzadas, bibliografía, tabla de contenidos o índices, puede ser necesario compilar dos o tres veces para que se generen correctamente.

Para que se encargue de esas repeticiones, usa `latexmk`:

```bash
latexmk -pdf main.tex
```

## 1.6 Estructura de un documento

```tex
\documentclass[12pt,a4paper]{article}
\usepackage[spanish]{babel}
\usepackage{amsmath}    % matemáticas
\usepackage{graphicx}   % imágenes
\usepackage{hyperref}   % enlaces

\title{Mi informe}
\author{Tu nombre}
\date{\today}

\begin{document}
\maketitle
\tableofcontents

\section{Introducción}
Texto con \textbf{negrita} y \emph{énfasis}.

\subsection{Objetivos}
Un párrafo nuevo se crea con una línea en blanco.
\end{document}
```

Lo que va antes de `\begin{document}` se llama **preámbulo**.

| Clase | Para |
|---|---|
| `article` | Trabajos y artículos |
| `report` | Informes largos con capítulos |
| `book` | Libros |
| `beamer` | Presentaciones |

## 1.7 Listas

```tex
\begin{itemize}      % con viñetas
  \item Uno
  \item Dos
\end{itemize}

\begin{enumerate}    % numerada
  \item Primero
  \item Segundo
\end{enumerate}
```

## 1.8 Matemáticas

```tex
En el texto: $E = mc^2$.

\begin{equation}
  x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
  \label{eq:cuadratica}
\end{equation}

La ecuación~\eqref{eq:cuadratica} resuelve la cuadrática.
```

| Quiero | Escribo |
|---|---|
| Superíndice y subíndice | `x^{2}`, `x_{1}` |
| Fracción | `\frac{a}{b}` |
| Raíz | `\sqrt{x}` |
| Sumatoria | `\sum_{i=1}^{n} i` |
| Integral | `\int_{0}^{1} x \, dx` |

## 1.9 Imágenes y tablas

```tex
\begin{figure}[htbp]
  \centering
  \includegraphics[width=0.6\textwidth]{grafico.png}
  \caption{Ventas por mes}
  \label{fig:ventas}
\end{figure}

\begin{table}[htbp]
  \centering
  \begin{tabular}{lr}
    \hline
    Producto & Precio \\
    \hline
    Libro    & 20 \\
    \hline
  \end{tabular}
  \caption{Precios}
\end{table}
```

Las figuras son flotantes: LaTeX decide su posición. Cítalas con
`\ref{fig:ventas}` en vez de escribir «la imagen de abajo».

## 1.10 Errores comunes

- Los caracteres `% $ & # _ { }` son especiales: escríbelos con `\` delante.
- `Undefined control sequence`: comando mal escrito o falta su paquete.
- Aparece `??` en lugar de un número: compila otra vez o revisa la etiqueta.

## Orden de lectura

### Escribir contenido

1. [Texto y formato](formato.md): énfasis, caracteres reservados y espacios.
2. [Matemáticas](matematicas.md): fórmulas en línea y destacadas.
3. [Tablas](tablas.md): filas, columnas y líneas que ayudan a leer.
4. [Imágenes y figuras](figuras.md): elementos flotantes con título y referencia.

### Documentos largos

5. [Varias ecuaciones, matrices y teoremas](ecuaciones.md): alinear pasos y numerar resultados.
6. [Referencias cruzadas y enlaces](referencias.md): Que LaTeX escriba los números.
7. [Bibliografía y citas](bibliografia.md): referencias consistentes y automáticas.

### Más allá del texto

8. [Órdenes propias y paquetes](comandos.md): escribir una vez lo que se repite.
9. [Diagramas con TikZ](tikz.md): dibujos y gráficas escritos con código.
10. [Presentaciones con Beamer](beamer.md): diapositivas con las mismas herramientas.

### Proyectos integradores

11. [Un informe completo](informe.md): portada, índice, figuras y bibliografía en un mismo documento.
