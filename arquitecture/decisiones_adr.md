# Registrar decisiones con ADR

Seis meses después nadie recuerda por qué se eligió PostgreSQL. Un **ADR** (*Architecture
Decision Record*) es una nota corta, de una página, que guarda **qué** se decidió y sobre
todo **por qué**. Vive en el repositorio, junto al código.

## Plantilla

```text
docs/decisiones/0004-usar-postgresql.md

# 4. Usar PostgreSQL

Estado: aceptada — 2026-03-14

## Contexto
Los pedidos necesitan transacciones y los informes combinan varias tablas.
El equipo conoce SQL. Se esperan unos 10 000 pedidos al mes.

## Decisión
Usaremos PostgreSQL como única base de datos.

## Alternativas
- MongoDB: esquema flexible, pero nadie del equipo la ha llevado en producción.
- SQLite: más simple, pero habrá varias copias de la API escribiendo.

## Consecuencias
+ Transacciones y consultas complejas sin piezas nuevas.
- Hay que gestionar migraciones y copias de seguridad.
```

## Reglas

- **Se numeran y no se borran.** Si cambia la decisión, se escribe otra que diga «sustituye
  a la 4», y la 4 pasa a «sustituida por la 9».
- **Las consecuencias incluyen las malas.** Toda decisión tiene un precio.
- Se revisan en un pull request, como cualquier cambio.

## Qué merece un ADR

Lo que sería caro cambiar: la base de datos, cómo se autentican los usuarios, dividir un
servicio, un formato público. No merece uno el nombre de una variable.

## Cómo comparar opciones

1. Escribe los **atributos de calidad** que importan aquí: rendimiento, coste, sencillez,
   seguridad, tiempo de entrega. No se pueden maximizar todos.
2. Ordénalos. «Todo es importante» no ayuda a decidir.
3. Descarta las opciones que no cumplan lo imprescindible.
4. Si quedan dudas, haz una **prueba pequeña** de uno o dos días con la parte más arriesgada.

Pregunta también si la decisión tiene **vuelta atrás**. Si la tiene, decide rápido y corrige.
Si no, dedícale tiempo.

## Error común

Escribir el ADR para justificar algo ya decidido, con alternativas que nadie consideró. Si no
hubo alternativas reales, dilo: también es información útil.

Sigue con el proyecto: [diseñar una tienda](proyecto_tienda.md).
