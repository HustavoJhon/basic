# Subir archivos con seguridad

Aceptar archivos de otras personas es de lo más delicado que hace una web. Si alguien consigue subir
un `.php` y abrirlo en el navegador, controla tu servidor.

## El formulario

```html
<form method="post" enctype="multipart/form-data">
  <input type="file" name="foto" accept="image/png,image/jpeg" required>
  <button>Subir</button>
</form>
```

Sin `enctype` llega solo el nombre. `accept` es una ayuda para elegir, **no una defensa**.

## Lo que recibes

`$_FILES['foto']` trae `name`, `type`, `size`, `tmp_name` y `error`. De ellos, `name` y `type` **los
escribe el navegador**: pueden decir cualquier cosa.

## Comprobar

```php
<?php
const MAXIMO = 2 * 1024 * 1024;
const TIPOS = ['image/png' => 'png', 'image/jpeg' => 'jpg'];

/** Devuelve el nombre con el que guardarlo o lanza un error para el usuario. */
function revisar(array $archivo): string
{
    match ($archivo['error']) {
        UPLOAD_ERR_OK => null,
        UPLOAD_ERR_INI_SIZE, UPLOAD_ERR_FORM_SIZE => throw new RuntimeException('Pesa demasiado'),
        UPLOAD_ERR_NO_FILE => throw new RuntimeException('Elige un archivo'),
        default => throw new RuntimeException('No se pudo subir'),
    };
    if (filesize($archivo['tmp_name']) > MAXIMO) {
        throw new RuntimeException('Pesa demasiado');
    }
    // Mira el contenido, no lo que dice el navegador.
    $tipo = (new finfo(FILEINFO_MIME_TYPE))->file($archivo['tmp_name']);
    $extension = TIPOS[$tipo] ?? throw new RuntimeException('Solo PNG o JPG');
    return bin2hex(random_bytes(16)) . ".$extension";
}

// Una imagen real y un programa disfrazado de imagen.
$png = tempnam(sys_get_temp_dir(), 'x');
file_put_contents($png, base64_decode(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=='
));
$malo = tempnam(sys_get_temp_dir(), 'x');
file_put_contents($malo, '<?php echo "dentro";');

$bueno = revisar(['error' => UPLOAD_ERR_OK, 'tmp_name' => $png, 'name' => 'a.png']);
echo strlen($bueno), "\n"; // 36
try {
    revisar(['error' => UPLOAD_ERR_OK, 'tmp_name' => $malo, 'name' => 'foto.png']);
} catch (RuntimeException $error) {
    echo $error->getMessage(), "\n"; // Solo PNG o JPG
}
```

## Guardar

```text
$nombre  = revisar($_FILES['foto']);
$destino = __DIR__ . '/../almacen/' . $nombre;     // fuera de public/
if (!move_uploaded_file($_FILES['foto']['tmp_name'], $destino)) {
    throw new RuntimeException('No se pudo guardar');
}
```

`move_uploaded_file` solo mueve archivos que de verdad llegaron en esta petición.

## Las reglas

1. **El nombre lo pones tú**, al azar. El original puede ser `../../index.php` o repetirse. Guárdalo
   en la base de datos si quieres enseñarlo.
2. **La extensión sale del tipo detectado**, de una lista corta.
3. **Fuera de la carpeta pública**, o en un almacenamiento aparte. Para mostrarlo, un script
   comprueba el permiso y lo envía con `readfile`.
4. Para imágenes, vuelve a generarlas con GD o Imagick: elimina lo que lleven escondido y los datos
   de ubicación.

## Límites de PHP

En `php.ini`: `upload_max_filesize` (2 MB por defecto) y `post_max_size`, que debe ser mayor. Si se
supera el segundo, `$_POST` y `$_FILES` llegan **vacíos** sin ningún error.

## Error común

Prohibir `.php` y permitir lo demás. Quedan `.phtml`, `.phar` y los que no conoces. Se hace al revés:
se permite lo que necesitas y nada más.

Sigue con una [API en PHP](api_json.md).
