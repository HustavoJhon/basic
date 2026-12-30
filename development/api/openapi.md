# Documentar con OpenAPI

**OpenAPI** describe una API en un archivo YAML o JSON: rutas, parámetros, cuerpos y
respuestas. Al ser un formato que leen las máquinas, sirve para mucho más que documentar.

## Un ejemplo completo

```yaml
openapi: 3.1.0
info:
  title: Librería
  version: 1.0.0
paths:
  /libros/{id}:
    get:
      summary: Obtener un libro
      operationId: obtenerLibro
      parameters:
        - name: id
          in: path
          required: true
          schema: { type: integer, minimum: 1 }
      responses:
        "200":
          description: El libro
          content:
            application/json:
              schema: { $ref: "#/components/schemas/Libro" }
        "404":
          description: No existe
          content:
            application/json:
              schema: { $ref: "#/components/schemas/Error" }
components:
  schemas:
    Libro:
      type: object
      required: [id, titulo]
      properties:
        id: { type: integer, examples: [42] }
        titulo: { type: string, minLength: 1, examples: [Rayuela] }
        paginas: { type: [integer, "null"] }
    Error:
      type: object
      required: [codigo, mensaje]
      properties:
        codigo: { type: string, examples: [no_encontrado] }
        mensaje: { type: string }
```

`$ref` reutiliza un esquema en varios sitios. `operationId` es el nombre que tendrá la función
en los clientes generados.

## Qué se consigue

| Herramienta | Para |
|---|---|
| Swagger UI, Scalar, Redoc | una web donde leer y probar la API |
| openapi-generator, openapi-typescript | clientes y tipos en otros lenguajes |
| Prism | un servidor falso para empezar la web antes que la API |
| Spectral | reglas: «toda ruta tiene resumen y respuesta de error» |

## Diseño primero o código primero

- **Diseño primero:** se escribe el archivo, se acuerda con quien la usará y después se
  programa. Bueno con varios equipos.
- **Código primero:** el framework lo genera a partir del código (ASP.NET, FastAPI, NestJS).
  Siempre coincide con lo que hay, pero se piensa menos el contrato.

## Validar con el mismo esquema

Las reglas (`required`, `minimum`, `minLength`) son JSON Schema. Muchas librerías las usan para
rechazar peticiones incorrectas, así que documentación y validación no se contradicen.

## Qué rompe a los clientes

| Cambio | ¿Rompe? |
|---|---|
| Añadir un campo opcional a la petición | no |
| Añadir un campo a la respuesta | no, si los clientes ignoran lo que no conocen |
| Añadir un campo obligatorio a la petición | sí |
| Quitar o renombrar un campo | sí |
| Cambiar el tipo o el significado | sí |

Herramientas como `oasdiff` comparan dos versiones del archivo y avisan en el pull request.

## Error común

Documentar solo el caso bueno. Quien usa la API pasa la mayor parte del tiempo con los
errores: incluye los 400, 401, 404 y 422 con su formato.

Sigue con el [proyecto](proyecto_tareas.md).
