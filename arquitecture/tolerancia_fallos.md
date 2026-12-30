# Tolerar fallos en la red

Una llamada dentro de tu programa funciona o lanza un error. Una llamada por red tiene una
tercera posibilidad: **no saber qué pasó**. La respuesta puede tardar, perderse o llegar
cuando ya no la esperas.

## 1. Tiempo máximo

Sin límite, una dependencia lenta retiene tus conexiones hasta que tú también te paras.
Toda llamada externa necesita uno.

```js
async function conLimite(promesa, ms) {
  let reloj;
  const limite = new Promise((_, rechazar) => {
    reloj = setTimeout(() => rechazar(new Error("Tiempo agotado")), ms);
  });
  try {
    return await Promise.race([promesa, limite]);
  } finally {
    clearTimeout(reloj);
  }
}

const lento = new Promise((listo) => setTimeout(listo, 100, "tarde"));
await conLimite(lento, 20).catch((error) => console.log(error.message)); // Tiempo agotado
```

## 2. Reintentos con espera creciente

```js
async function reintentar(tarea, intentos = 4, base = 10) {
  for (let i = 1; ; i++) {
    try {
      return await tarea(i);
    } catch (error) {
      if (i === intentos) throw error;
      const espera = base * 2 ** (i - 1); // 10, 20, 40…
      const azar = Math.random() * espera; // evita que todos vuelvan a la vez
      await new Promise((listo) => setTimeout(listo, espera + azar));
    }
  }
}

const resultado = await reintentar(async (intento) => {
  if (intento < 3) throw new Error("503");
  return `bien al intento ${intento}`;
});
console.log(resultado); // bien al intento 3
```

Solo se reintenta lo **temporal** (tiempo agotado, 503, 429). Un 400 fallará igual mil veces.

Y solo si repetir no hace daño: cobrar dos veces no es lo mismo que leer dos veces. Para eso
está la **idempotencia**: enviar un identificador único y que el servidor devuelva el
resultado anterior si ya lo procesó.

## 3. Cortacircuitos

Si un servicio lleva fallando un minuto, seguir llamándolo lo hunde más y te hace esperar.
El cortacircuitos (*circuit breaker*) deja de intentarlo un rato:

```text
CERRADO ──muchos fallos──▶ ABIERTO ──pasa un tiempo──▶ SEMIABIERTO
   ▲                      (falla al instante)               │
   └────────────── la prueba funciona ──────────────────────┘
```

## 4. Plan B y aislamiento

- **Degradar:** si fallan las recomendaciones, muestra los más vendidos, no un error.
- **Mamparos:** un máximo de conexiones por dependencia, para que una lenta no las gaste
  todas.
- **Cola:** lo que puede esperar (correos, informes) se encola y se procesa después.

## Error común

Reintentar en todos los niveles. Si la web reintenta 3 veces, la API otras 3 y el servicio
otras 3, un solo clic produce 27 llamadas justo cuando el sistema está peor. Reintenta en un
único sitio.

Sigue con los [eventos](eventos.md).
