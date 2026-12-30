# Autorización: roles y permisos

**Autenticar** es saber quién eres. **Autorizar** es decidir qué puedes hacer. La primera sin
la segunda es el fallo más frecuente y más grave de las API.

## 401 o 403

| Código | Significa | Qué hace el cliente |
|---|---|---|
| 401 | no sé quién eres | iniciar sesión |
| 403 | sé quién eres y no puedes | nada: repetirlo no ayuda |
| 404 | no existe, o no quiero decirte que existe | |

## El fallo número uno: no comprobar el dueño

```js
const facturas = new Map([[7, { id: 7, dueno: "ada", total: 90 }]]);

// Mal: cualquiera con sesión prueba números hasta ver facturas ajenas.
const verMal = (usuario, id) => facturas.get(id);

// Bien: el dueño forma parte de la búsqueda.
function ver(usuario, id) {
  const factura = facturas.get(id);
  if (!factura || factura.dueno !== usuario) return { estado: 404 };
  return { estado: 200, factura };
}

console.log(verMal("eva", 7).total); // 90
console.log(ver("eva", 7).estado); // 404
console.log(ver("ada", 7).estado); // 200
```

Se conoce como **IDOR** o BOLA y encabeza la lista de riesgos de API de OWASP. Un id difícil
de adivinar (UUID) lo dificulta, pero no lo arregla: los enlaces se comparten.

## Roles y permisos

```js
const permisosDe = {
  lector: ["articulos:leer"],
  editor: ["articulos:leer", "articulos:editar"],
  admin: ["articulos:leer", "articulos:editar", "usuarios:borrar"],
};

const puede = (rol, permiso) => permisosDe[rol]?.includes(permiso) ?? false;

console.log(puede("editor", "articulos:editar")); // true
console.log(puede("editor", "usuarios:borrar")); // false
console.log(puede("desconocido", "articulos:leer")); // false
```

El código pregunta por el **permiso**, no por el rol. Así, crear el rol «revisor» es cambiar
una tabla y no buscar cada `if (rol === "admin")`.

Si depende de los datos («el autor puede editar su artículo hasta que se publica»), se
comprueba con el objeto delante, no solo con el rol.

## Alcances

Un *scope* limita lo que puede hacer un **token**, aunque el usuario pueda más. Una
aplicación que solo muestra tu calendario pide `calendario:leer` y no puede borrar nada.

## Reglas

- **Denegar por defecto.** Un rol desconocido no puede nada.
- Comprobar **siempre en el servidor**. Ocultar el botón es comodidad, no seguridad.
- Revisar los campos que se aceptan: si se copia el cuerpo entero sobre el usuario, alguien
  enviará `{"rol": "admin"}`.
- Una prueba por ruta que intente entrar con otro usuario.

Sigue con [CORS](cors.md).
