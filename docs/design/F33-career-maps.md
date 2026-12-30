# F33 — Mapas de carrera

Las rutas de Aprender dicen en qué orden estudiar una tecnología. Los mapas responden a otra
pregunta: qué tecnologías hacen falta, y en qué orden, para trabajar de algo. Son la primera
pestaña de Roadmap (`4`).

| Mapa | Etapas |
|---|---|
| Frontend | la página · programar · aplicaciones · nivel profesional |
| Backend | la base · tu lenguaje · datos y servicios · nivel profesional |
| Full stack | la página · programar · el servidor · el producto |
| DevOps | el sistema · automatizar · servidores · entregar |
| Datos | la base · trabajar con datos · contar y predecir |
| Sistemas | el entorno · tu lenguaje · por debajo |
| Blockchain | programar · entender la cadena · contratos |

## Un mapa no tiene contenido propio

`career/catalog.rs` es declarativo. Cada paso nombra una tecnología y los módulos de su ruta que
hacen falta; el avance se deduce de esas lecciones, así que nunca contradice al resto de
pantallas. Una prueba comprueba que los módulos existen, que no se repiten y que van en el orden
de su ruta.

| Paso | Cuenta para terminar |
|---|---|
| imprescindible | sí |
| elige uno | solo la opción más avanzada; sin empezar ninguna, la primera |
| opcional | no |
| fuera de BASIC | no: la profesión lo pide, pero no hay lecciones |

Lo que falta se muestra a propósito: un mapa de frontend sin React haría creer que se ha
terminado. Cuando se escriba su ruta, basta con cambiar `outside` por `core`.

## Cómo se ve

Con altura suficiente, un resumen une las etapas en una línea que se llena con su avance y acaba en
la meta. Debajo, el camino paso a paso: la placa de una tecnología va llena si ya se ha empezado y
solo tintada si no. Lo recorrido se pinta en verde. Si sobra altura, los pasos se separan; si falta,
el resumen se reduce a una barra y desaparecen antes los adornos que los datos.

El detalle enseña el logotipo de la tecnología, para qué sirve el paso, la lección que toca y sus
módulos. Tecnologías usa las mismas piezas (`identity` y `module_lines`, en `screens/widgets.rs`).

## Uso

`[` `]` cambia de profesión, que se recuerda en la tabla `meta` sin cambiar el esquema. El cursor
empieza en el paso que toca. `c` abre su siguiente lección y `Enter`, la ruta de la tecnología en
esa lección.

El código está en `career/` (modelo y mapas), `app/career.rs` (selección y navegación) y
`ui/screens/career.rs`.
