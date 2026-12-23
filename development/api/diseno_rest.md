# Diseñar una API REST

## 1. Rutas con sustantivos en plural

| Acción | Método y ruta | Respuesta correcta |
|---|---|---|
| Listar | `GET /productos` | `200` |
| Ver uno | `GET /productos/7` | `200` |
| Crear | `POST /productos` | `201` y cabecera `Location` |
| Reemplazar | `PUT /productos/7` | `200` o `204` |
| Cambiar una parte | `PATCH /productos/7` | `200` o `204` |
| Borrar | `DELETE /productos/7` | `204` |

Evita verbos como `/crearProducto`: la acción ya la indica el método.

## 2. Métodos seguros e idempotentes

- **Seguro:** no cambia datos. `GET`.
- **Idempotente:** repetirlo deja el mismo resultado. `GET`, `PUT`, `DELETE`.
- `POST` no es idempotente: enviarlo dos veces puede crear dos pedidos.

## 3. Códigos de estado

| Familia | Significa |
|---|---|
| `2xx` | Salió bien |
| `3xx` | Redirección o contenido sin cambios |
| `4xx` | Error de quien pide |
| `5xx` | Error del servidor |

Además de los [más comunes](what_is.md), conviene conocer `409` (conflicto), `422`
(formato correcto, datos no válidos) y `429` (demasiadas peticiones).

## 4. Errores con formato uniforme

```json
{
  "error": {
    "codigo": "EMAIL_REPETIDO",
    "mensaje": "Ya existe una cuenta con ese correo.",
    "campo": "email"
  }
}
```

Nunca respondas `200` con un error dentro, ni envíes trazas internas.

## 5. Filtrar, ordenar y paginar

```http
GET /productos?categoria=libros&orden=-precio&pagina=2&limite=20
```

Pon siempre un límite máximo. Con listas enormes o que cambian mucho, es mejor
paginar con un cursor (`?despues_de=abc123`).

## 6. Versiones

```http
GET /v1/productos
```

Añadir un campo no suele romper a nadie. Quitarlo o cambiar su tipo, sí: eso
necesita una versión nueva.

## 7. Documentación

Describe la API con **OpenAPI**. A partir de ese archivo se genera documentación
interactiva y clientes.

## Pruébala con curl

```bash
curl https://jsonplaceholder.typicode.com/posts/1

curl -i -X POST https://jsonplaceholder.typicode.com/posts \
  -H "Content-Type: application/json" \
  -d '{"title":"Hola","body":"Prueba","userId":1}'
```

## Lista de comprobación

- [ ] Rutas en plural y sin verbos.
- [ ] Códigos de estado correctos.
- [ ] Errores con el mismo formato.
- [ ] Listas paginadas.
- [ ] HTTPS, validación de datos y límite de peticiones.
