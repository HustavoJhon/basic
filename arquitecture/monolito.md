# 5 y 6. Monolito y monolito modular

## Monolito

Toda la aplicación se construye y se despliega como una sola unidad.

```text
┌─────────── una aplicación ───────────┐
│  usuarios   catálogo   pedidos       │ ──▶ base de datos
└──────────────────────────────────────┘
```

**«Monolito» no significa «mal hecho».** Describe cómo se despliega, no la
calidad del código.

### Ventajas

- Un proyecto, un despliegue y un sitio donde buscar errores.
- Las partes se llaman con funciones normales, sin fallos de red.
- Una transacción de base de datos puede cubrir toda la operación.

### Inconvenientes

- Cualquier cambio obliga a desplegar todo.
- Escala entero, aunque solo una parte tenga carga.
- Sin disciplina, todo termina dependiendo de todo.

## Monolito modular

Sigue siendo **un único despliegue**, pero por dentro tiene módulos con
fronteras claras. Cada módulo ofrece una interfaz pública y esconde lo demás.

```text
src/
├── usuarios/
│   ├── index.js        # lo único que otros módulos pueden importar
│   └── interno/
├── catalogo/
│   ├── index.js
│   └── interno/
└── pedidos/
    ├── index.js
    └── interno/
```

### Reglas

1. Un módulo solo usa la interfaz pública de otro.
2. Cada módulo es dueño de sus tablas; nadie más las consulta.
3. No hay dependencias circulares entre módulos.
4. Se agrupa por tema del negocio (`pedidos`), no por tipo técnico (`controllers`).

### Por qué interesa

Tiene casi toda la simplicidad del monolito, y si algún día un módulo necesita
ser un servicio, ya tiene la frontera dibujada.

## Comparación

| | Monolito | Modular | Microservicios |
|---|---|---|---|
| Despliegues | 1 | 1 | Muchos |
| Fronteras | Opcionales | Por convenio y herramientas | Forzadas por la red |
| Complejidad operativa | Baja | Baja | Alta |
| Transacciones | Sencillas | Sencillas | Difíciles |

## Cuándo usarlos

Para la mayoría de proyectos nuevos, un monolito bien ordenado es un buen punto
de partida. Pasa a [microservicios](microservicios.md) cuando haya un motivo.
