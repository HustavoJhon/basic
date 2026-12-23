# 9. Cliente-servidor

## Qué es

El **cliente** pide algo y el **servidor** lo atiende y responde. Es la base de
la web, del correo y de casi cualquier aplicación conectada.

```text
Cliente (navegador, móvil)            Servidor
        │ ── GET /productos ───────────▶ │
        │ ◀── 200 OK + JSON ──────────── │
```

## Cómo funciona, paso a paso

1. El navegador averigua la IP del dominio mediante DNS.
2. Abre una conexión, cifrada si usa HTTPS.
3. Envía la petición.
4. El servidor la procesa y consulta la base de datos si hace falta.
5. Devuelve un código de estado y el contenido.

## Reparto de niveles

| Niveles | Reparto | Ejemplo |
|---|---|---|
| 2 | Cliente y base de datos | Aplicación de escritorio conectada a la BD |
| 3 | Cliente, servidor y base de datos | La mayoría de las webs |
| N | Añade caché, balanceador, colas… | Sistemas grandes |

## ¿Dónde se genera la página?

- **En el servidor (SSR):** llega HTML listo. Bueno para SEO y primera carga.
- **En el cliente (SPA):** llega JavaScript que pide datos y pinta. Bueno para
  aplicaciones muy interactivas.

## Ventajas e inconvenientes

- **A favor:** datos y reglas centralizados; un servidor atiende a muchos clientes.
- **En contra:** si el servidor cae, nadie trabaja; además puede saturarse.

## La alternativa: P2P

En una red entre pares cada nodo es cliente y servidor a la vez, como en
BitTorrent o en [blockchain](../learning/blockchain/README.md).

## Error común

Confiar en el cliente. Cualquiera puede modificar lo que envía su navegador: el
servidor tiene que validar siempre los datos y los permisos.

Continúa en [API](../development/api/README.md).
