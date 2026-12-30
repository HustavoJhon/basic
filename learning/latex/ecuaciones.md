# Varias ecuaciones, matrices y teoremas

## Alinear pasos

En `align`, cada `&` marca el punto que se alinea, normalmente el igual, y `\\` cambia de línea:

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath}
\begin{document}
\begin{align}
  (a+b)^2 &= (a+b)(a+b) \notag \\
          &= a^2 + ab + ba + b^2 \notag \\
          &= a^2 + 2ab + b^2 \label{eq:cuadrado}
\end{align}

Con $a = b = 1$, la ecuación~\eqref{eq:cuadrado} da 4.
\end{document}
```

`\notag` quita el número de una línea y `align*`, el de todas. La última no lleva `\\`: añadiría un
renglón vacío.

## Elegir el entorno

| Entorno | Para |
|---|---|
| `equation` | una fórmula con número |
| `align` | varias, alineadas |
| `gather` | varias, centradas y sin alinear |
| `multline` | una demasiado larga para un renglón |
| `split`, dentro de `equation` | varios renglones con un solo número |

## Matrices y sistemas

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath}
\begin{document}
\[
  A =
  \begin{pmatrix}
    1 & 0 & 2 \\
    0 & 3 & 1
  \end{pmatrix}
  \qquad
  \det B =
  \begin{vmatrix}
    a & b \\
    c & d
  \end{vmatrix}
  = ad - bc
\]
\[
  \left\{
  \begin{aligned}
    2x + y &= 5 \\
     x - y &= 1
  \end{aligned}
  \right.
  \quad\Rightarrow\quad x = 2,\ y = 1
\]
\end{document}
```

`pmatrix` pone paréntesis, `bmatrix` corchetes, `vmatrix` barras y `matrix`, nada. Los puntos
suspensivos son `\cdots`, `\vdots` y `\ddots`.

## Teoremas

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath, amsthm}

\newtheorem{teorema}{Teorema}[section]
\newtheorem{lema}[teorema]{Lema}
\theoremstyle{definition}
\newtheorem{definicion}[teorema]{Definición}

\begin{document}
\section{Números pares}

\begin{definicion}
  Un entero $n$ es \emph{par} si $n = 2k$ para algún entero $k$.
\end{definicion}

\begin{teorema}\label{teo:suma}
  La suma de dos números pares es par.
\end{teorema}

\begin{proof}
  Si $n = 2k$ y $m = 2j$, entonces $n + m = 2(k + j)$.
\end{proof}

El teorema~\ref{teo:suma} no vale para los impares.
\end{document}
```

`[section]` reinicia la cuenta en cada sección; `[teorema]` hace que compartan numeración.
`proof` añade el cuadradito final.

## Error común

Poner `align` dentro de `equation` o de `\[…\]`. `align` ya es una fórmula destacada; dentro de
otra se usa `aligned`.

Sigue con las [tablas](tablas.md).
