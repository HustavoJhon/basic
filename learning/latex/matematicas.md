# Fórmulas matemáticas

Es la razón por la que mucha gente aprende LaTeX. Hay dos modos: **en línea**, con `$…$`, y
**destacado**, en su propio renglón.

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath, amssymb}
\begin{document}

El área de un círculo es $A = \pi r^2$, con $r > 0$.

\[
  x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
\]

\begin{equation}
  \sum_{i=1}^{n} i = \frac{n(n+1)}{2}
  \label{eq:suma}
\end{equation}

Según la ecuación~\eqref{eq:suma}, los cien primeros suman 5050.

\end{document}
```

`\[…\]` no lleva número; `equation`, sí. Evita `$$…$$`: es de TeX y deja mal los espacios.

## Lo básico

| Escribo | Es |
|---|---|
| `x^2`, `x^{10}` | potencia; con más de un carácter, llaves |
| `x_1`, `a_{ij}` | subíndice |
| `\frac{a}{b}` | fracción |
| `\sqrt{x}`, `\sqrt[3]{x}` | raíces |
| `\alpha`, `\Omega` | letras griegas |
| `\leq \geq \neq \approx` | comparaciones |
| `\in \subset \cup \cap` | conjuntos |
| `\to \Rightarrow \iff` | flechas |
| `\mathbb{R}` | los números reales |

## Límites, sumas e integrales

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath}
\begin{document}
\[
  \lim_{x \to 0} \frac{\sin x}{x} = 1
  \qquad
  \int_{0}^{1} x^2 \, dx = \frac{1}{3}
  \qquad
  \prod_{k=1}^{n} k = n!
\]
\end{document}
```

`\,` separa un poco el `dx`; `\qquad` deja un hueco grande.

## Paréntesis que crecen

`(\frac{a}{b})` se queda pequeño. Con `\left(` y `\right)` se adaptan al contenido:
`\left( \frac{a}{b} \right)`. Siempre van por parejas; si solo quieres uno, el otro es un punto:
`\right.`

## Texto dentro de una fórmula

Las letras se entienden como variables: `$max$` es m·a·x. Para nombres de función usa `\max`,
`\sin` o `\log`, y para palabras, `\text{…}`:

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{amsmath}
\begin{document}
\[
  |x| =
  \begin{cases}
    x  & \text{si } x \geq 0 \\
    -x & \text{si } x < 0
  \end{cases}
\]
\end{document}
```

## Error común

Dejar una línea en blanco dentro de una fórmula. LaTeX la entiende como un párrafo nuevo y falla con
`Missing $ inserted`, el mismo aviso que da un `_` fuera de `$…$`.

Sigue con [varias ecuaciones y matrices](ecuaciones.md).
