# Composer y la carga automática

**Composer** instala las bibliotecas que usa tu proyecto y carga tus clases sin escribir `require`
por todas partes.

## Empezar

```text
composer init
composer require monolog/monolog
composer require --dev phpunit/phpunit
```

| Archivo | Qué es | ¿A Git? |
|---|---|---|
| `composer.json` | lo que pides: «Monolog 3» | sí |
| `composer.lock` | lo que se instaló exactamente: «3.7.0» | sí, en aplicaciones |
| `vendor/` | el código descargado | no |

## install no es update

- `composer install` instala **lo que dice el lock**. Es lo que se ejecuta en otro equipo y en
  producción.
- `composer update` busca versiones nuevas y cambia el lock. Se hace a propósito y se prueba.

En producción: `composer install --no-dev --optimize-autoloader`.

## Versiones

| Escribo | Acepta |
|---|---|
| `^3.2` | desde 3.2 hasta antes de 4.0; lo habitual |
| `~3.2.1` | desde 3.2.1 hasta antes de 3.3 |
| `3.2.1` | solo esa |

## Tus clases: PSR-4

El **espacio de nombres** se corresponde con la carpeta:

```json
{
  "name": "ada/tienda",
  "require": { "php": ">=8.3" },
  "autoload": {
    "psr-4": { "Tienda\\": "src/" }
  },
  "autoload-dev": {
    "psr-4": { "Tienda\\Tests\\": "tests/" }
  },
  "scripts": {
    "test": "phpunit",
    "servir": "php -S localhost:8000 -t public"
  }
}
```

```text
src/Pedidos/Pedido.php   →   namespace Tienda\Pedidos;  class Pedido
```

Una clase por archivo, con el mismo nombre y las mismas mayúsculas. Tras cambiar `autoload`, ejecuta
`composer dump-autoload`.

En el archivo de entrada basta una línea:

```text
require __DIR__ . '/../vendor/autoload.php';

use Tienda\Pedidos\Pedido;

$pedido = new Pedido();
```

## Cómo funciona por dentro

PHP llama a una función cuando encuentra una clase que no conoce. Composer registra una parecida a
esta:

```php
<?php
$raiz = sys_get_temp_dir() . '/psr4';
@mkdir("$raiz/Pedidos", recursive: true);
file_put_contents("$raiz/Pedidos/Pedido.php",
    '<?php namespace Tienda\Pedidos; class Pedido { public string $id = "P-1"; }');

spl_autoload_register(function (string $clase) use ($raiz): void {
    $prefijo = 'Tienda\\';
    if (str_starts_with($clase, $prefijo)) {
        $relativa = str_replace('\\', '/', substr($clase, strlen($prefijo)));
        require "$raiz/$relativa.php";
    }
});

echo (new Tienda\Pedidos\Pedido())->id, "\n"; // P-1
```

## Organización habitual

```text
public/index.php    lo único que ve el servidor web
src/                tu código
tests/
vendor/
```

Si la raíz del servidor es la carpeta del proyecto y no `public/`, cualquiera puede pedir
`composer.json` o `.env`.

## Mantenerlo sano

`composer outdated` enseña lo que se ha quedado viejo y `composer audit`, lo que tiene fallos de
seguridad conocidos.

## Error común

`Class "X" not found` en el servidor y no en tu equipo: el archivo se llama `pedido.php` y la clase,
`Pedido`. macOS y Windows no distinguen mayúsculas; Linux, sí.

Sigue con [subir archivos](subir_archivos.md).
