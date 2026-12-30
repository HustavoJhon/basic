# Arquitectura

La arquitectura de software es el conjunto de decisiones difíciles de cambiar:
en qué partes se divide un sistema, qué hace cada una y cómo se comunican.

## ¿Cuántas arquitecturas hay?

No existe un número oficial: cada autor las agrupa a su manera. Aquí están las
**11 más usadas**, ordenadas según la pregunta que responden.

### Grupo A. ¿Cómo organizo el código por dentro?

| N.º | Arquitectura | Idea en una frase |
|---|---|---|
| 1 | [Por capas](capas.md) | Presentación, negocio y datos, una encima de otra |
| 2 | [MVC](mvc.md) | Separar los datos, la pantalla y quien los coordina |
| 3 | [Hexagonal](hexagonal.md) | El dominio en el centro, conectado por puertos y adaptadores |
| 4 | [Clean y Onion](clean.md) | Anillos cuyas dependencias apuntan siempre hacia dentro |

### Grupo B. ¿Cómo lo divido y lo despliego?

| N.º | Arquitectura | Idea en una frase |
|---|---|---|
| 5 | [Monolito](monolito.md) | Toda la aplicación se despliega como una unidad |
| 6 | [Monolito modular](monolito.md#monolito-modular) | Un solo despliegue con módulos bien separados |
| 7 | [Microservicios](microservicios.md) | Servicios pequeños que se despliegan por separado |
| 8 | [Serverless](serverless.md) | Funciones que el proveedor ejecuta bajo demanda |

### Grupo C. ¿Cómo se comunican las partes?

| N.º | Arquitectura | Idea en una frase |
|---|---|---|
| 9 | [Cliente-servidor](cliente_servidor.md) | Uno pide y el otro responde |
| 10 | [Orientada a eventos](eventos.md) | Uno avisa de lo que pasó y reacciona quien quiera |
| 11 | [CQRS](cqrs.md) | Un modelo para escribir y otro para leer |

> **Los grupos se combinan.** No eliges una de las once, sino una respuesta por
> pregunta. Ejemplo: un monolito modular (B), con código hexagonal (A), que
> atiende a una web por cliente-servidor (C).

## ¿Cuál elijo?

| Situación | Punto de partida razonable |
|---|---|
| Estoy aprendiendo o es un CRUD pequeño | Monolito con capas o MVC |
| Hay muchas reglas de negocio | Monolito modular con hexagonal o Clean |
| Varios equipos se estorban al desplegar | Microservicios, extraídos poco a poco |
| Tareas esporádicas o carga muy irregular | Serverless |
| Una acción dispara muchas reacciones | Eventos |
| Se lee muchísimo más de lo que se escribe | CQRS, solo en esa parte |

**Regla práctica:** empieza por lo más simple que resuelva el problema de hoy y
complícalo cuando aparezca un problema concreto, no por si acaso.

## Orden de estudio recomendado

### Principios

1. [Acoplamiento y cohesión](acoplamiento.md): las dos medidas que explican casi todos los demás consejos.
2. [Principios SOLID](solid.md): cinco criterios para que el código admita cambios.
3. [Cliente-servidor](cliente_servidor.md): quién pide y quién responde.
4. [Dibujar la arquitectura con C4](diagramas_c4.md): un mapa del sistema en cuatro niveles.

### Organizar una aplicación

5. [Arquitectura por capas](capas.md): separar presentación, negocio y datos.
6. [MVC](mvc.md): modelo, vista y controlador.
7. [Inyección de dependencias](inyeccion_dependencias.md): recibir lo que se necesita en lugar de crearlo dentro.
8. [Patrones de diseño](patrones_diseno.md): soluciones con nombre a problemas repetidos.

### Proteger el dominio

9. [Diseño guiado por el dominio](ddd.md): que el código hable el idioma del negocio.
10. [Repositorio y unidad de trabajo](repositorio.md): guardar objetos sin que las reglas conozcan la base de datos.
11. [Arquitectura hexagonal](hexagonal.md): el dominio en el centro, con puertos y adaptadores.
12. [Clean Architecture y Onion](clean.md): las dependencias apuntan hacia dentro.
13. [Monolito y monolito modular](monolito.md): un solo despliegue bien dividido.

### Sistemas distribuidos

14. [Tolerar fallos en la red](tolerancia_fallos.md): qué hacer cuando no se sabe si la llamada llegó.
15. [Microservicios](microservicios.md): servicios independientes y su coste real.
16. [Serverless](serverless.md): funciones bajo demanda.
17. [Arquitectura orientada a eventos](eventos.md): reaccionar a lo que ocurre sin conocerse.
18. [CQRS](cqrs.md): separar escritura y lectura.
19. [Escalar y usar caché](escalado_y_cache.md): atender más carga sin rehacer el sistema.

### Decidir y documentar

20. [Registrar decisiones con ADR](decisiones_adr.md): dejar escrito qué se decidió y por qué.

### Proyectos integradores

21. [Diseñar una tienda en línea](proyecto_tienda.md): del encargo a los diagramas, con sus casos difíciles.

## Tres palabras que se confunden

- **Principio:** una guía general. Ejemplo: responsabilidad única.
- **Patrón de diseño:** solución a un problema entre unas pocas clases. Ejemplo:
  Strategy.
- **Arquitectura:** la forma del sistema completo. Ejemplo: microservicios.

## Vocabulario

- **Acoplamiento:** cuánto depende una parte de otra. Interesa que sea bajo.
- **Cohesión:** cuánto se relaciona lo que vive junto. Interesa que sea alta.
- **Dominio:** el problema real que resuelve el programa y sus reglas.
- **Escalar en vertical:** una máquina más potente. **En horizontal:** más máquinas.
