# F26 — Biblioteca visual de tecnologías

Explorar deja de ser una lista de carpetas. Al abrirlo aparece una biblioteca con
17 tecnologías, cada una con su logotipo de texto, sus documentos y su progreso.

```text
Explorar → Tecnología → Documento → Lector
```

## De dónde salen los datos

No hay un segundo catálogo ni un segundo indexador:

1. `infra::index` recorre el vault como siempre y, además, lee del frontmatter los
   campos `technology`, `level` y `type`.
2. `technology::classify` decide, con reglas puras, a qué tecnología pertenece cada
   documento, qué clase de material es y qué nivel declara.
3. `technology::library` guarda el resultado en SQLite (migración 6) y lo resume.

| Tabla | Contenido |
|---|---|
| `document_metadata` | campos de clasificación del frontmatter |
| `document_technologies` | asociación documento–tecnología y su motivo |
| `document_profiles` | tipo de material y nivel de cada documento |
| `technology_favorites` | tecnologías favoritas |

Las tres primeras se pueden borrar y reconstruir. Si cambian las reglas o la
configuración, se reclasifica al arrancar sin reindexar. Ninguna nota se modifica.

El registro de `technology/mod.rs` solo describe cada tecnología: nombre, marca,
descripción y nombres con los que se la reconoce.

## Asociación

| Motivo | Cuándo cuenta |
|---|---|
| manual | la ruta está en `[technologies.paths]`; sustituye a todo lo demás |
| metadatos | el frontmatter declara `technology`; sustituye a la detección |
| carpeta | una carpeta lleva su nombre; gana la más interna |
| título | la tecnología es el sujeto del título o del nombre del archivo |
| etiqueta | una etiqueta es exactamente uno de sus nombres |
| contenido | no hay nada más, el título la menciona y al menos el 60 % del código etiquetado es suyo |

Mencionar no es documentar. «Introducción a JavaScript» es documentación de
JavaScript; «Hoy migré de Java a JavaScript» y «Runner de C#» no pertenecen a
ninguna. API y arquitectura son temas transversales: `php/api/login.md` es de PHP.

La vista de cada tecnología muestra el motivo en «Selección». Lo que no se asocia
sigue en «Todos los documentos» (`a`), con el filtro «Sin tecnología».

Para corregir un caso, en `config.toml`:

```toml
[technologies.paths]
"resources/note/flask_azure_kubernetes.md" = ["python", "docker"]
"notas/rust" = ["rust"]          # una carpeta entera
"notas/rust/viaje.md" = []       # ninguna
```

O, en una nota nueva:

```yaml
---
technology: [rust, sql]
level: avanzado
type: curso
---
```

## Secciones

Cada documento aparece en una sola sección: punto de partida, fundamentos,
principiante, intermedio, avanzado, documentación, cursos, proyectos, ejercicios o
referencias. Solo se muestran las que tienen algo.

El nivel nunca se inventa. Sale del frontmatter, del título o de una carpeta como
`1 Fundamentals`; sin esa evidencia, el documento va a «Documentación».

El material de Code Lab va en dos secciones propias, en color aqua: lecciones y
problemas. Un documento que contiene enunciados sigue siendo un documento.

## Logotipos

`ui/logos.rs` contiene un dibujo propio por tecnología. Cada carácter es un píxel y
su letra elige un color del tema; se pinta con medios bloques (`▀▄█`), sin imágenes
ni Nerd Fonts. De una sola definición salen:

| Tamaño | Celdas | Uso |
|---|---|---|
| ampliado | hasta 48×14 | ficha de la tecnología, con bordes suavizados |
| normal | hasta 24×7 | cuadrícula y fichas medianas |
| compacto | hasta 16×4 | marca tipográfica para terminales medianas |
| marca | 5×1 | listas |

Un logotipo que no cabe pasa al tamaño siguiente; nunca se recorta. Los de las
tecnologías sin contenido se ven apagados.

## Distribución

| Terminal | Biblioteca | Tecnología |
|---|---|---|
| 160×45 | 5 columnas de logotipos | ficha ampliada y lista |
| 120×35 | 4 columnas de logotipos | ficha y lista |
| 100×30, 80×24 | cuadrícula compacta | cabecera y lista |
| más estrecha | lista con marcas | cabecera y lista |

## Atajos

| Tecla | Biblioteca | Tecnología |
|---|---|---|
| flechas, `hjkl` | mover | `j`/`k` mover, `Tab` cambiar de sección |
| `/` | buscar tecnología | buscar por título, ruta o contenido |
| `o` | orden: biblioteca, A–Z o actividad | igual, dentro de cada sección |
| `s`, `d` | — | filtrar por estado o por nivel |
| `f` | tecnología favorita | documento favorito (`F`, la tecnología) |
| `c` | continuar o empezar | igual |
| `x` | practicar en Code Lab | igual |
| `n` | nueva nota en su carpeta | igual |
| `a` | todos los documentos | — |
| `Esc` | quitar la búsqueda o volver | quitar filtros o volver |

En el lector, `t` abre la tecnología del documento; en Code Lab, su documentación.
Al volver se conserva la posición, y si se avanzó con `]` queda seleccionado el
último documento leído. En Aprender, el modo «explorar» lista las tecnologías con
material, con el progreso de documentos, lecciones y problemas por separado.

## Verificación

- Pruebas de las reglas con rutas reales del vault y con menciones que no deben
  contar, del tamaño de cada logotipo y de la navegación completa.
- Capturas entre 160×45 y 66×22 y recorrido en una terminal real sobre una copia de
  una base v5.
