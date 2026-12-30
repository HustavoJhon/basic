# API

Notas sobre interfaces de programación de aplicaciones (APIs).

## Orden de lectura

### Fundamentos

1. [Qué es una API](what_is.md): un contrato para que dos programas se entiendan.
2. [HTTP por dentro](http.md): métodos, cabeceras y cuerpo de una petición real.
3. [Estilos de API](estilos.md): REST, GraphQL, gRPC, SOAP y WebSocket.

### Diseño REST

4. [Rutas y recursos](diseno_rest.md): sustantivos en plural y métodos con significado.
5. [Filtrar, ordenar y paginar](paginacion.md): listas grandes sin devolverlo todo.

### Autenticación

6. [Mecanismos de autenticación](autenticacion.md): API key, sesión, JWT y OAuth.
7. [Autorización: roles y permisos](permisos.md): decidir qué puede hacer quien ya ha entrado.
8. [CORS](cors.md): por qué el navegador bloquea lo que la terminal permite.

### Rendimiento y fiabilidad

9. [Caché HTTP](cache_http.md): la petición más rápida es la que no se hace.
10. [Límites, reintentos e idempotencia](limites.md): protegerse de los abusos y repetir sin duplicar.
11. [Webhooks](webhooks.md): que el otro sistema avise cuando pase algo.

### Evolucionar una API

12. [Documentar con OpenAPI](openapi.md): una descripción que se puede leer y ejecutar.
13. [Probar una API](pruebas.md): usarla como un cliente y comprobar lo que responde.

### Proyectos integradores

14. [Una API de tareas](proyecto_tareas.md): validación, permisos, errores y paginación en un solo archivo.
