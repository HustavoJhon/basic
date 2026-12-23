# 8. Serverless

## Qué es

Escribes funciones y el proveedor de nube se ocupa de los servidores: los crea
cuando llega trabajo y los apaga cuando termina. Servidores hay; lo que no hay es
que administrarlos.

```text
Petición HTTP ─┐
Archivo subido ├──▶ función ──▶ base de datos / almacenamiento
Horario (cron) ┘
```

## Dos conceptos

- **FaaS** (*Function as a Service*): tus funciones. AWS Lambda, Azure Functions,
  Google Cloud Functions, Cloudflare Workers.
- **BaaS** (*Backend as a Service*): piezas ya hechas, como autenticación o base
  de datos. Firebase, Supabase.

## Ejemplo

```js
// Función al estilo de AWS Lambda detrás de una API HTTP.
export const handler = async (evento) => {
  const nombre = evento.queryStringParameters?.nombre ?? "mundo";
  return {
    statusCode: 200,
    body: JSON.stringify({ mensaje: `Hola, ${nombre}` }),
  };
};
```

## Ventajas

- Escala sola, normalmente también hasta cero.
- Se paga por uso, algo muy conveniente con poco tráfico.
- Menos tareas de mantenimiento.

## Inconvenientes

- **Arranque en frío:** la primera petición tras un rato puede tardar más.
- Hay límites de duración y memoria.
- Con tráfico alto y constante puede salir más caro que un servidor.
- Te atas a los servicios de un proveedor.

## Cuándo usarla

- **Sí:** webhooks, tareas programadas, procesar archivos, cargas con picos.
- **No:** procesos muy largos o que exigen una latencia mínima constante.

## Error común

Guardar estado en la memoria de la función. La siguiente petición puede llegar a
otra instancia: guárdalo en una base de datos o en almacenamiento externo.
