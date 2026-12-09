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
