# PHP: formularios, base de datos y sesiones

## 1. Recibir un formulario

```php
<?php
if ($_SERVER['REQUEST_METHOD'] === 'POST') {
    $email = filter_input(INPUT_POST, 'email', FILTER_VALIDATE_EMAIL);
    if (!$email) {
        http_response_code(422);
        exit('Correo no válido');
    }
}
```

`$_GET` contiene los datos de la URL; `$_POST`, los del cuerpo del formulario.

## 2. Conectar con PDO

```php
<?php
$db = new PDO(
    'mysql:host=localhost;dbname=tienda;charset=utf8mb4',
    getenv('DB_USER'),
    getenv('DB_PASS'),
    [
        PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
        PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
    ],
);
```

## 3. CRUD con consultas preparadas

```php
<?php
// Crear
$db->prepare('INSERT INTO productos (nombre, precio) VALUES (?, ?)')
   ->execute(['Libro', 20]);

// Leer
$consulta = $db->prepare('SELECT * FROM productos WHERE precio < ?');
$consulta->execute([50]);
$productos = $consulta->fetchAll();

// Actualizar
$db->prepare('UPDATE productos SET precio = ? WHERE id = ?')->execute([25, 1]);

// Borrar
$db->prepare('DELETE FROM productos WHERE id = ?')->execute([1]);
```

## 4. Contraseñas y sesión

```php
<?php
// Al registrar
$hash = password_hash($clave, PASSWORD_DEFAULT);

// Al entrar
session_start();
if ($usuario && password_verify($clave, $usuario['hash'])) {
    session_regenerate_id(true);
    $_SESSION['usuario_id'] = $usuario['id'];
}

// Al salir
$_SESSION = [];
session_destroy();
```

## 5. Transacciones

Todo o nada: útil para guardar un pedido y descontar el stock.

```php
<?php
$db->beginTransaction();
try {
    // varias consultas...
    $db->commit();
} catch (Throwable $e) {
    $db->rollBack();
    throw $e;
}
```

## 6. Los tres fallos de seguridad más típicos

| Fallo | Qué permite | Cómo evitarlo |
|---|---|---|
| Inyección SQL | Alterar tu consulta | Consultas preparadas, nunca concatenar |
| XSS | Ejecutar JavaScript ajeno en tu página | `htmlspecialchars()` al mostrar datos |
| CSRF | Enviar formularios en nombre del usuario | Un token secreto por sesión en cada formulario |

Para organizar todo esto, mira [MVC](../../arquitecture/mvc.md).
