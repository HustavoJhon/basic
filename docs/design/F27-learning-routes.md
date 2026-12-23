# F27 — Rutas de aprendizaje y Code Lab integrado

BASIC pasa de siete secciones a cuatro y organiza el vault como un curso: se elige
una tecnología, se sigue una ruta ordenada y cada tema se practica en Code Lab.

```text
Aprender → Tecnología → Lección → Comprender → Practicar → Completar → Siguiente
```

## Navegación

| Sección | Contiene |
|---|---|
| `1` Inicio | continuar cada ruta, práctica y notas recientes |
| `2` Aprender | tecnologías, rutas, lecciones, material, documentos y repaso |
| `3` Code Lab | ejercicios por dificultad y lenguaje, o los de una lección |
| `4` Progreso | dominio por tecnología, actividad, heatmap y Pomodoro |

Explorar se integra en Aprender. Repasar deja de ser una sección, pero la
repetición espaciada sigue igual: `r` repasa una lección y `Espacio` `r` abre todos
los repasos pendientes. No se ha borrado ningún dato.

## Rutas

`route/catalog/` es un plan de estudios declarativo para las 17 tecnologías. Cada
lección tiene título, resumen, conceptos y un identificador estable
(`javascript/const`); su número (`02.3`) es su posición y no depende de qué
documentos existan. Las etapas son fundamentos, básico, intermedio, avanzado y
proyectos.

El plan no contiene explicaciones. Al cargar se une con lo que ya existe:

1. Un documento va a una sola lección, por su nombre y, si no basta, por su carpeta.
   Que un texto mencione un tema no lo convierte en su explicación.
2. Si varias lecciones se explican en un mismo documento, cada una enlaza con su
   encabezado real; el documento no se duplica.
3. Los ejercicios y cuestionarios de Code Lab se enlazan por su identificador.
4. Lo que no tiene nada se muestra como «sin contenido» y cuenta como pendiente de
   escribir, no como lección disponible.

Se puede corregir con `a` en el lector, en el material o en la lección, o desde el
propio Markdown:

```yaml
lesson: javascript/const
```

## Estado de una lección

Siempre se deduce; no hay un segundo sistema de seguimiento.

| Estado | Cuándo |
|---|---|
| pendiente | nada empezado |
| en curso | se ha abierto su documento, su cuestionario o un ejercicio |
| falta practicar | explicación marcada como comprendida |
| completada | comprendida, cuestionario superado y ejercicios fáciles resueltos |

- Abrir una lección nunca la completa ni desbloquea nada.
- Los módulos avanzados y los proyectos esperan a que se complete el 60 % de las
  lecciones anteriores con contenido. Se pueden consultar insistiendo.
- Dentro de una lección, un ejercicio medio pide uno fácil y uno difícil, uno del
  nivel anterior. En Code Lab, por libre, no hay restricciones.
- El dominio es la última etapa con al menos un 80 % completado, sin saltarse
  ninguna.

## Code Lab

- JavaScript se une a C#: 32 ejercicios con pistas, casos visibles y ocultos,
  ejecutados con el Node.js local. Todas las soluciones se comprueban con Node real.
- Desde una lección, `x` muestra solo sus ejercicios, de fácil a difícil, con los
  conceptos que se practican.
- El intento guarda el lenguaje de su ejercicio y se registra el tiempo activo; una
  pausa de más de dos minutos no cuenta.
- Un concepto solo aparece en el repaso cuando se ha empezado a trabajar.

## Datos

La migración 7 añade dos tablas y no modifica ninguna:

| Tabla | Contenido |
|---|---|
| `lesson_documents` | asociaciones hechas a mano |
| `lesson_sections` | secciones comprendidas de documentos compartidos |

`migrations/0007_lessons.down.sql` la revierte. Ninguna nota se modifica.

## Módulos

| Archivo | Responsabilidad |
|---|---|
| `route/catalog/` | planes de estudio |
| `route/plan.rs` | unión con documentos y ejercicios, estados, bloqueo y dominio |
| `route/links.rs` | asociaciones manuales |
| `app/study.rs` | acciones de una lección, repaso, tiempo y progreso |
| `ui/screens/study.rs` | pantalla de una lección |
| `code_lab/runners/javascript.rs` | ejecución con Node.js |

`basic route [tecnología] [--missing] [--json]` muestra la ruta y lo que falta por
documentar.

## Pruebas

Cubren la navegación, el orden y la estabilidad de las rutas, la asignación de
documentos, los estados, los bloqueos, el flujo completo de una lección, las
asociaciones manuales, el repaso limitado a una lección, el progreso por tecnología
y que cada ejercicio pertenezca a exactamente una lección.

```bash
cargo test
cargo test real_node -- --ignored   # requiere Node.js
```
