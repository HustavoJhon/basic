# Bibliografía y citas

Las fuentes se guardan en un archivo `.bib`. En el texto solo citas una **clave**; LaTeX numera,
ordena y escribe la lista.

## El archivo fuentes.bib

```bibtex
@book{knuth1984,
  author    = {Knuth, Donald E.},
  title     = {The {TeX}book},
  publisher = {Addison-Wesley},
  year      = {1984}
}

@article{lamport1978,
  author  = {Lamport, Leslie},
  title   = {Time, Clocks, and the Ordering of Events in a Distributed System},
  journal = {Communications of the ACM},
  volume  = {21},
  number  = {7},
  pages   = {558--565},
  year    = {1978}
}

@misc{latexproject,
  author       = {{The LaTeX Project}},
  title        = {LaTeX -- A document preparation system},
  howpublished = {\url{https://www.latex-project.org}},
  note         = {Consultado el 3 de marzo de 2026}
}
```

- Varios autores se separan con `and`, no con comas: `{Ada Vega and Luis Soto}`.
- Las llaves de más protegen las mayúsculas (`{TeX}`) y los nombres de organizaciones.

## El documento

```latex
\documentclass{article}
\usepackage[spanish]{babel}
\usepackage[hidelinks]{hyperref}
\begin{document}
TeX nació para componer libros~\cite{knuth1984}, y Lamport creó LaTeX sobre él. Antes había
escrito sobre relojes lógicos~\cite[p.~559]{lamport1978}. Hoy lo mantiene un
equipo~\cite{latexproject}.

\bibliographystyle{plain}
\bibliography{fuentes}
\end{document}
```

Solo aparecen las obras citadas. `\nocite{clave}` incluye una sin citarla.

## Compilar

BibTeX es otro programa, y por eso hacen falta varias pasadas:

```text
pdflatex informe      apunta qué se cita
bibtex informe        prepara la lista
pdflatex informe      la incluye
pdflatex informe      coloca los números
```

`latexmk -pdf informe` o `tectonic informe.tex` lo hacen solos.

## biblatex, la opción moderna

Más estilos, mejor español y se configura desde el documento. Usa `biber` en lugar de `bibtex`:

```text
\usepackage[backend=biber, style=apa]{biblatex}
\addbibresource{fuentes.bib}
…
\textcite{knuth1984} explica…      →  Knuth (1984) explica…
…una idea \parencite{knuth1984}.   →  (Knuth, 1984)
\printbibliography
```

Pregunta primero qué estilo piden. Muchas revistas dan su propia plantilla y hay que usar esa.

## De dónde salen las fichas

- Google Académico: «Citar» → BibTeX. Revísalas, suelen tener errores.
- `doi2bib.org`, a partir del DOI.
- **Zotero** con Better BibTeX guarda tus fuentes y mantiene el `.bib` al día.

## Error común

Sale `[?]`: la clave está mal escrita, falta ejecutar BibTeX o hay un error en el `.bib`. Mira el
archivo `.blg`, que es el registro de BibTeX.

Sigue con [órdenes propias](comandos.md).
