# Imágenes y figuras

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{graphicx}
\begin{document}

En la figura~\ref{fig:logo} aparece una imagen de ejemplo.

\begin{figure}[htbp]
  \centering
  \includegraphics[width=0.6\linewidth]{example-image-a}
  \caption{Una imagen de prueba}
  \label{fig:logo}
\end{figure}

\end{document}
```

`example-image-a` viene con el paquete `mwe`, para probar sin tener un archivo. En tu documento
será `\includegraphics{img/grafica}`; no hace falta escribir la extensión.

> `\label` va **después** de `\caption`. Antes, apunta a la sección y sale un número equivocado.

## ¿Por qué se mueve?

Una figura es un **flotante**: LaTeX la coloca donde no deje huecos. `[htbp]` son los sitios que le
permites:

| Letra | Sitio |
|---|---|
| `h` | aquí, si cabe |
| `t` | arriba de una página |
| `b` | abajo |
| `p` | una página solo de figuras |

Por eso se escribe «en la figura 3» y nunca «en la figura siguiente». Si tiene que ir justo ahí,
`[H]` con el paquete `float`; si se acumulan al final, `\FloatBarrier` de `placeins`.

## Tamaño

`width=0.6\linewidth` se adapta al ancho disponible; `width=8cm` es fijo. Da solo uno de los dos,
ancho o alto, para no deformarla.

## Varias juntas

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage{graphicx, subcaption}
\begin{document}
\begin{figure}[htbp]
  \centering
  \begin{subfigure}{0.45\linewidth}
    \includegraphics[width=\linewidth]{example-image-a}
    \caption{Antes}
    \label{fig:antes}
  \end{subfigure}\hfill
  \begin{subfigure}{0.45\linewidth}
    \includegraphics[width=\linewidth]{example-image-b}
    \caption{Después}
    \label{fig:despues}
  \end{subfigure}
  \caption{Comparación del resultado}
\end{figure}

La mejora se ve en la figura~\ref{fig:despues}.
\end{document}
```

## Formato

- **PDF** para gráficos y diagramas: se ven nítidos a cualquier tamaño.
- **PNG** para capturas de pantalla.
- **JPG** para fotografías.

SVG no se admite directamente; conviértelo antes a PDF con Inkscape o `rsvg-convert`.

## Carpeta de imágenes

`\graphicspath{{img/}{fotos/}}` en el preámbulo evita repetir la ruta. Cada carpeta lleva su propio
par de llaves y termina en `/`.

## Error común

`File 'x' not found`. Casi siempre es una mayúscula, un espacio en el nombre o que compilas desde
otra carpeta: las rutas parten del archivo principal.

Sigue con las [referencias](referencias.md).
