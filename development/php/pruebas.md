# Pruebas con PHPUnit

Una prueba automática comprueba en un segundo lo que a mano te llevaría cinco minutos, y lo hace
siempre igual.

```text
composer require --dev phpunit/phpunit
vendor/bin/phpunit tests
```

## La primera

```text
src/Carrito.php
tests/CarritoTest.php      ← el nombre termina en Test
```

```php
<?php
// src/Carrito.php
namespace Tienda;

use InvalidArgumentException;

final class Carrito
{
    /** @var array<string, array{int, int}> */
    private array $lineas = [];

    public function agregar(string $producto, int $centimos, int $cantidad = 1): void
    {
        if ($cantidad < 1) {
            throw new InvalidArgumentException('La cantidad debe ser positiva');
        }
        $anterior = $this->lineas[$producto][1] ?? 0;
        $this->lineas[$producto] = [$centimos, $anterior + $cantidad];
    }

    public function total(): int
    {
        return array_sum(array_map(fn($l) => $l[0] * $l[1], $this->lineas));
    }
}
```

```php
<?php
// tests/CarritoTest.php
namespace Tienda\Tests;

use InvalidArgumentException;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;
use Tienda\Carrito;

final class CarritoTest extends TestCase
{
    public function testSumaCantidadesDelMismoProducto(): void
    {
        $carrito = new Carrito();
        $carrito->agregar('pan', 120);
        $carrito->agregar('pan', 120, 2);

        self::assertSame(360, $carrito->total());
    }

    #[DataProvider('cantidadesMalas')]
    public function testRechazaCantidadesQueNoSonPositivas(int $cantidad): void
    {
        $this->expectException(InvalidArgumentException::class);
        (new Carrito())->agregar('pan', 120, $cantidad);
    }

    /** @return iterable<string, array{int}> */
    public static function cantidadesMalas(): iterable
    {
        yield 'cero' => [0];
        yield 'negativa' => [-3];
    }
}
```

Las tres partes: **preparar**, **actuar** y **comprobar**. `DataProvider` repite la prueba con cada
caso y el nombre (`cero`) aparece si falla.

## Comprobaciones

| Método | Comprueba |
|---|---|
| `assertSame` | igual y del mismo tipo (`===`); úsalo por defecto |
| `assertEquals` | igual (`==`): `1` y `'1'` pasan |
| `assertCount`, `assertContains` | listas |
| `assertTrue`, `assertNull` | valores concretos |
| `expectException` | que lo siguiente lance ese error |

## Dobles

Lo que habla con el exterior se sustituye:

```text
$correo = $this->createMock(Correo::class);
$correo->expects($this->once())->method('enviar')->with('ada@example.com');

(new Registro($correo))->crear('ada@example.com');
```

Solo funciona si la clase **recibe** el correo. Si hace `new CorreoSmtp()` por dentro, no hay manera
de cambiarlo.

## Con base de datos

`setUp()` se ejecuta antes de cada prueba: crea ahí un SQLite en memoria con las tablas, y cada una
empieza de cero.

## Qué probar

- Las reglas y sus **bordes**: vacío, cero, uno, el máximo.
- Cada fallo que encuentres: primero la prueba que falla y después el arreglo.
- No la propia PHP ni los métodos que solo devuelven una propiedad.

## Más herramientas

**PHPStan** encuentra errores de tipos sin ejecutar nada y **PHP-CS-Fixer** unifica el estilo. Junto
con las pruebas, se ejecutan solas en [GitHub Actions](../../tools/github/actions.md).

## Error común

Probar cómo está hecho en vez de qué hace. Si al reorganizar el código sin cambiar el resultado se
rompen veinte pruebas, estaban mirando por dentro.

Sigue con el [proyecto](task/README.md).
