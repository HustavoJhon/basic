# 1. Arquitectura por capas

## Qué es

Divide la aplicación en capas apiladas. Cada una tiene una responsabilidad y
solo habla con la que tiene justo debajo.

```text
┌──────────────────────────┐
│ Presentación             │  pantallas, controladores, API
├──────────────────────────┤
│ Negocio                  │  reglas, cálculos, validaciones
├──────────────────────────┤
│ Acceso a datos           │  consultas, repositorios
├──────────────────────────┤
│ Base de datos            │
└──────────────────────────┘
```

## Cómo funciona, paso a paso

Un cliente compra un producto:

1. **Presentación** recibe la petición y comprueba su formato.
2. **Negocio** verifica que haya stock y calcula el total.
3. **Acceso a datos** guarda el pedido.
4. La respuesta sube por el mismo camino.

## Ejemplo

```js
// Datos
const pedidos = [];
const repositorio = { guardar: (pedido) => pedidos.push(pedido) };

// Negocio
function comprar(producto, cantidad) {
  if (cantidad > producto.stock) throw new Error("Sin stock");
  const pedido = { producto: producto.nombre, total: producto.precio * cantidad };
  repositorio.guardar(pedido);
  return pedido;
}

// Presentación
const pedido = comprar({ nombre: "Libro", precio: 20, stock: 5 }, 2);
console.log(`Total: ${pedido.total}`); // Total: 40
```

## Ventajas

- Fácil de entender y muy conocida.
- Cada capa se puede modificar con poco impacto en las otras.

## Inconvenientes

- El negocio depende de los datos: cambiar la base de datos puede afectarle.
- Aparecen capas que solo pasan la llamada a la siguiente sin aportar nada.

## Cuándo usarla

- **Sí:** CRUD, aplicaciones internas, primeros proyectos.
- **No:** dominios con reglas complejas que quieras probar aislados. Mira
  [hexagonal](hexagonal.md).

## Capas no es lo mismo que niveles

Una **capa** (*layer*) separa código; un **nivel** (*tier*) separa máquinas. Las
cuatro capas pueden vivir en un único servidor.

## Error común

Poner reglas de negocio en el controlador «porque es rápido». Cuando otra
pantalla necesite la misma regla, tocará copiarla.
