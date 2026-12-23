# Fundamentos de PHP

Los ejemplos usan PHP 8 o posterior.

## Ejecutar PHP

```bash
php archivo.php            # ejecutar un script
php -S localhost:8000      # servidor de desarrollo en la carpeta actual
```

## 1. Variables y tipos

```php
<?php
declare(strict_types=1);

$nombre = 'Ada';     // string
$edad = 36;          // int
$altura = 1.65;      // float
$activa = true;      // bool
$nada = null;

echo "Hola, $nombre"; // las comillas dobles interpretan variables
echo 'Hola, $nombre'; // las simples no
```

El punto une textos: `'Hola ' . $nombre`.

## 2. Comparar

Usa `===`, que compara valor y tipo. Con `==`, PHP convierte los tipos antes, y
`'1' == 1` es verdadero.

## 3. Arreglos

```php
<?php
$frutas = ['pera', 'uva'];                    // lista
$persona = ['nombre' => 'Ada', 'edad' => 36]; // asociativo

$frutas[] = 'kiwi';
foreach ($persona as $clave => $valor) {
    echo "$clave: $valor\n";
}

$mayusculas = array_map('strtoupper', $frutas);
$cortas = array_filter($frutas, fn($f) => strlen($f) <= 3);
```

## 4. Condicionales

```php
<?php
$nota = 15;
$resultado = match (true) {
    $nota >= 18 => 'Excelente',
    $nota >= 11 => 'Aprobado',
    default => 'Desaprobado',
};
echo $resultado; // Aprobado

$usuario = $_GET['usuario'] ?? 'invitado'; // valor si no existe
```

## 5. Funciones

```php
<?php
function sumar(int $a, int $b = 0): int {
    return $a + $b;
}
echo sumar(2, 3); // 5
```

## 6. Clases

```php
<?php
class Producto {
    public function __construct(
        private string $nombre,
        private float $precio,
    ) {}

    public function conIva(float $iva = 0.18): float {
        return $this->precio * (1 + $iva);
    }
}

$libro = new Producto('Dune', 100);
echo $libro->conIva(); // 118
```

## 7. Errores

```php
<?php
try {
    throw new InvalidArgumentException('Dato no válido');
} catch (InvalidArgumentException $e) {
    echo $e->getMessage();
} finally {
    echo 'Fin';
}
```

## 8. Composer

Gestor de dependencias de PHP.

```bash
composer init
composer require monolog/monolog
```

Sube `composer.json` y `composer.lock` al repositorio, pero no `vendor/`.

Sigue con [formularios y base de datos](web_y_datos.md).
