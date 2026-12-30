# Escalar y usar caché

Escalar es atender más carga sin rehacer el sistema. Antes de nada, **mide**: casi siempre el
cuello de botella es una consulta sin índice, no la falta de servidores.

## En vertical y en horizontal

| | Vertical | Horizontal |
|---|---|---|
| Qué es | una máquina mayor | más máquinas iguales |
| A favor | no cambia el código | sin techo claro; tolera que caiga una |
| En contra | tiene un límite y es un punto único de fallo | el estado hay que sacarlo fuera |

## Sin estado

Para repartir peticiones entre varias copias, ninguna puede guardar nada propio: la sesión en
su memoria o los archivos en su disco se pierden al saltar a otra.

```text
                    ┌─▶ API 1 ─┐
Cliente ─▶ Balanceador ─▶ API 2 ─┼─▶ Base de datos, caché, archivos
                    └─▶ API 3 ─┘
```

El **balanceador** reparte y deja de enviar tráfico a la copia que no responde.

## Caché

Guardar cerca un resultado caro para no repetirlo.

```js
class Cache {
  #datos = new Map();
  constructor(ms, ahora = Date.now) {
    this.ms = ms;
    this.ahora = ahora;
  }
  obtener(clave, calcular) {
    const guardado = this.#datos.get(clave);
    if (guardado && guardado.hasta > this.ahora()) return guardado.valor;
    const valor = calcular();
    this.#datos.set(clave, { valor, hasta: this.ahora() + this.ms });
    return valor;
  }
  olvidar(clave) {
    this.#datos.delete(clave);
  }
}

let consultas = 0;
const cache = new Cache(1000);
const precio = () => cache.obtener("precio:7", () => (consultas++, 45));
precio();
precio();
console.log(consultas); // 1
cache.olvidar("precio:7"); // al cambiar el precio
precio();
console.log(consultas); // 2
```

Es la estrategia más usada, *cache-aside*: mira en la caché, y si no está, calcula y guarda.

**Lo difícil es saber cuándo deja de valer.** Dos herramientas: un tiempo de vida, que limita
cuánto puede durar un dato viejo, y borrar la clave al modificar el original.

## La base de datos

De menos a más complicado:

1. Índices y consultas mejores.
2. Caché de lo que más se lee.
3. **Réplicas de lectura:** copias que reciben los cambios con un pequeño retraso.
4. **Particionar** los datos entre servidores (*sharding*). Los `JOIN` y las transacciones
   entre partes dejan de ser posibles o sencillos: el último recurso.

## Errores comunes

- Guardar en caché datos de un usuario con una clave que no lo incluye: otro los verá.
- **Estampida:** caduca una clave muy pedida y mil peticiones la recalculan a la vez. Se
  evita dejando que solo una la calcule.
- Leer de una réplica justo después de escribir y no encontrar lo que se acaba de guardar.

Sigue con [CQRS](cqrs.md).
