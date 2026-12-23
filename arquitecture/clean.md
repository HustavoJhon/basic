# 4. Clean Architecture y Onion

## Qué son

Dos formas de aplicar la misma idea que la [hexagonal](hexagonal.md): el negocio
en el centro y los detalles técnicos fuera. Se dibujan como anillos.

```text
┌───────────────────────────────────────────┐
│ Frameworks y drivers: web, BD, UI         │
│  ┌─────────────────────────────────────┐  │
│  │ Adaptadores: controladores, repos   │  │
│  │  ┌───────────────────────────────┐  │  │
│  │  │ Casos de uso                  │  │  │
│  │  │  ┌─────────────────────────┐  │  │  │
│  │  │  │ Entidades               │  │  │  │
│  │  │  └─────────────────────────┘  │  │  │
│  │  └───────────────────────────────┘  │  │
│  └─────────────────────────────────────┘  │
└───────────────────────────────────────────┘
```

## La regla de dependencia

**El código de un anillo solo puede conocer a los anillos interiores.** Una
entidad no sabe que existe una base de datos.

Cuando un caso de uso necesita guardar algo, define una interfaz y un anillo
exterior la implementa. Así la llamada va hacia fuera, pero la dependencia del
código sigue apuntando hacia dentro.

## Los cuatro anillos

1. **Entidades:** reglas que existirían aunque no hubiera software.
2. **Casos de uso:** lo que hace la aplicación, como «cancelar pedido».
3. **Adaptadores:** traducen entre los casos de uso y el exterior.
4. **Frameworks y drivers:** detalles reemplazables.

## Diferencias entre las tres

| | Hexagonal | Onion | Clean |
|---|---|---|---|
| Autor | Alistair Cockburn | Jeffrey Palermo | Robert C. Martin |
| Año de publicación | 2005 | 2008 | 2012 |
| Pone el foco en | Puertos y adaptadores | Capas alrededor del dominio | Casos de uso y regla de dependencia |
| Capas internas | No las fija | Dominio, servicios, aplicación | Entidades y casos de uso |

En la práctica se parecen tanto que muchos equipos mezclan sus nombres.

## Ventajas e inconvenientes

- **A favor:** el negocio se prueba rápido y los frameworks se pueden cambiar.
- **En contra:** más archivos, más interfaces y más conversiones entre objetos.

## Cuándo usarla

- **Sí:** proyectos de larga vida con reglas de negocio importantes.
- **No:** un CRUD. Tendrías cuatro archivos para copiar los mismos campos.

## Error común

Crear las carpetas de los anillos y no respetar la regla de dependencia. Lo que
define la arquitectura son las dependencias, no los nombres de las carpetas.
