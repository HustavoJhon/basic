# Autenticación en APIs

- **Autenticación:** ¿quién eres? Si falla, `401`.
- **Autorización:** ¿puedes hacer esto? Si falla, `403`.

## Cuatro mecanismos frecuentes

### 1. API key

Una clave por aplicación, enviada en una cabecera. Es sencilla y va bien entre
servidores. Identifica a la aplicación, no a la persona.

### 2. Sesión con cookie

1. El usuario envía su contraseña.
2. El servidor crea una sesión y devuelve su identificador en una cookie.
3. El navegador la envía en cada petición.

Marca la cookie como `HttpOnly`, `Secure` y `SameSite`. Es una buena opción para
webs tradicionales, y cerrar la sesión es inmediato.

### 3. Token JWT

Un texto firmado con tres partes: `cabecera.datos.firma`.

```http
Authorization: Bearer eyJhbGciOi...
```

- El servidor comprueba la firma sin consultar una sesión.
- **No va cifrado:** cualquiera puede leer sus datos. No guardes secretos dentro.
- Es difícil de anular antes de que caduque, así que dale poca duración.

### 4. OAuth 2.0 y OpenID Connect

OAuth 2.0 permite que una aplicación acceda a datos tuyos en otro servicio **sin
conocer tu contraseña**. OpenID Connect le añade la identidad: es lo que hay detrás
de muchos botones «Entrar con Google».

## Guardar contraseñas

Nunca en texto plano ni con MD5 o SHA-256 a secas. Usa una función lenta creada
para contraseñas: **Argon2id** o **bcrypt**.

## Errores comunes

- Subir claves al repositorio. Usa variables de entorno y, si se filtró una,
  cámbiala: borrarla del último commit no basta.
- Comprobar que hay sesión, pero no que el pedido 7 sea de ese usuario.
- Enviar tokens en la URL: quedan guardados en historiales y logs.
- Creer que CORS protege la API. Solo limita a los navegadores.
