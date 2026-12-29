# F32 — Inglés: un idioma como ruta principal

El inglés es la primera tecnología del registro (`ingles`) y abre la biblioteca de Aprender.
No es un lenguaje de programación, pero encaja en el mismo modelo: módulos, lecciones,
documentos del vault y un cuestionario por lección.

| Módulo | Lecciones | Etapa |
|---|---|---|
| Primeros pasos | 9 | fundamentos |
| Frases de cada día | 13 | básico |
| Contar lo que pasa | 11 | intermedio |
| Expresar más | 10 | intermedio |
| Avanzado | 5 | avanzado |
| Inglés para programadores | 5 | proyectos |

Son 53 lecciones, 159 preguntas y 530 frases. Los documentos están en `learning/ingles/`.

## Practicar escribiendo

No hay ejercicios de Code Lab. Cada lección declara diez frases con su traducción
(`LessonSpec::phrases`), que se escriben con el motor de mecanografía y sin límite de tiempo:

- **Copiar**: se ven la frase y la traducción. Se supera con el 95 % de precisión.
- **Traducir de memoria**: solo se ve el español y un guion por cada letra. Un fallo descubre
  la letra, y no se avanza hasta escribirla; así una palabra equivocada no descoloca el resto.
  Se supera con el 80 % de letras acertadas a la primera, porque suele haber más de una
  traducción correcta. Las mayúsculas no importan y no se señala la tecla en el teclado.

Las frases salen en otro orden cada vez.

## Progreso

Una lección se completa al comprender la explicación, superar el cuestionario y copiar las
frases. Traducirlas suma, pero no se exige.

Las sesiones se guardan en `typing_sessions` como `ingles/to-be/copiar` y
`ingles/to-be/traducir`, sin cambios en el esquema. Las traducciones no cuentan en la velocidad
media, la mejor marca ni las teclas débiles: miden lo que se recuerda.

Los documentos y la ruta repiten las frases; una prueba comprueba que coinciden.
