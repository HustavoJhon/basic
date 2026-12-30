# Dibujar la arquitectura con C4

Un diagrama útil responde a una pregunta. El modelo **C4** propone cuatro niveles, como un
mapa en el que te acercas poco a poco:

| Nivel | Qué enseña | Para quién |
|---|---|---|
| 1. Contexto | el sistema, sus usuarios y los sistemas externos | cualquiera |
| 2. Contenedores | lo que se ejecuta por separado: web, API, base de datos | técnicos |
| 3. Componentes | las piezas dentro de un contenedor | quien trabaja en él |
| 4. Código | clases y funciones | casi nunca hace falta |

> Aquí «contenedor» no significa Docker: es cualquier cosa que se ejecuta o guarda datos.

Con los dos primeros niveles basta en la mayoría de los proyectos.

## Nivel 1: contexto

```text
┌─────────┐  compra   ┌──────────────┐  cobra   ┌──────────────────┐
│ Cliente │ ────────▶ │ Tienda       │ ───────▶ │ Pasarela de pago │
└─────────┘           │ [el sistema] │          │ [externo]        │
                      └──────────────┘          └──────────────────┘
```

No aparece ninguna tecnología. Solo quién lo usa y de quién depende.

## Nivel 2: contenedores

```text
┌──────────────┐ JSON/HTTPS ┌─────────────┐   SQL   ┌──────────────┐
│ Web          │ ─────────▶ │ API         │ ──────▶ │ Base de datos│
│ [JavaScript] │            │ [C#, .NET]  │         │ [PostgreSQL] │
└──────────────┘            └─────────────┘         └──────────────┘
```

Ahora cada caja dice con qué está hecha y cada flecha, qué viaja por ella.

## Dibujarlo con texto

Mermaid convierte texto en un diagrama y GitHub lo muestra dentro de un Markdown. Al ser
texto, los cambios se revisan en un pull request como el código.

```mermaid
flowchart LR
    cliente([Cliente]) -->|compra| web[Web<br/>JavaScript]
    web -->|JSON/HTTPS| api[API<br/>.NET]
    api -->|SQL| bd[(PostgreSQL)]
    api -->|cobra| pago[Pasarela de pago]
```

## Reglas para que se entienda

- Un título que diga qué se ve: «Contenedores de la tienda».
- Un verbo en cada flecha. Una línea sin texto obliga a adivinar.
- Una sola escala por dibujo: no mezcles el sistema entero con una clase.
- Si no cabe en una pantalla, son dos diagramas.

## Error común

Dibujar todo con mucho detalle el primer día y no volver a tocarlo. Un diagrama falso es
peor que ninguno: mantén los niveles 1 y 2, que cambian poco, y deja que el código cuente
lo demás.

Sigue con [cliente-servidor](cliente_servidor.md).
