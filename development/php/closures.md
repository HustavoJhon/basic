# Funciones anónimas y argumentos

## Closures y funciones flecha

```php
<?php
$descuento = 0.1;

$conUse = function (float $precio) use ($descuento): float {
    return $precio * (1 - $descuento);
};
$flecha = fn(float $precio): float => $precio * (1 - $descuento);

echo $conUse(50), "\n"; // 45
echo $flecha(50), "\n"; // 45
```

Una función normal **no ve** las variables de fuera: hay que pedirlas con `use`. La flecha las ve
sola, pero solo admite una expresión.

Se copia el valor del momento en que se crea. Para compartir la variable, `use (&$total)`:

```php
<?php
$total = 0;
$sumar = function (int $n) use (&$total): void {
    $total += $n;
};
array_map($sumar, [1, 2, 3]);
echo $total, "\n"; // 6
```

## Funciones que crean funciones

```php
<?php
function multiplicador(int $factor): Closure
{
    return fn(int $n): int => $n * $factor;
}

$doble = multiplicador(2);
echo $doble(21), "\n"; // 42
echo implode(' ', array_map(multiplicador(3), [1, 2, 3])), "\n"; // 3 6 9
```

## Usar una función existente

`strtoupper(...)`, con tres puntos, la convierte en un valor sin llamarla:

```php
<?php
echo implode(' ', array_map(strtoupper(...), ['a', 'b'])), "\n"; // A B
```

Es mejor que pasar el nombre como texto: el editor la reconoce y avisa si no existe. Sirve también
con métodos: `$this->validar(...)`.

## Argumentos con nombre

```php
<?php
function crearUsuario(string $nombre, bool $activo = true, string $rol = 'lector'): string
{
    return "$nombre, $rol, " . ($activo ? 'activo' : 'inactivo');
}

echo crearUsuario('Ada', rol: 'admin'), "\n"; // Ada, admin, activo
```

Se saltan los opcionales y se entiende qué es cada valor. A cambio, el nombre del parámetro pasa a
ser parte del contrato: cambiarlo rompe a quien lo use.

## Cantidad variable

```php
<?php
function media(float ...$numeros): float
{
    return $numeros === [] ? 0.0 : array_sum($numeros) / count($numeros);
}

echo media(4, 8), "\n";         // 6
echo media(...[1, 2, 3]), "\n"; // 2
```

## Generadores

`yield` entrega los valores de uno en uno, sin tenerlos todos en memoria:

```php
<?php
function rango(int $hasta): Generator
{
    for ($i = 1; $i <= $hasta; $i++) {
        yield $i;
    }
}

$suma = 0;
foreach (rango(1_000_000) as $n) {
    $suma += $n;
}
echo $suma, "\n"; // 500000500000
```

Es la manera de leer un archivo enorme línea a línea.

## Error común

Olvidar `declare(strict_types=1)` al principio del archivo. Sin él, PHP convierte `"5"` en 5 al
llamar a una función con tipos y los errores aparecen lejos de su origen.

Sigue con [archivos y JSON](archivos_json.md).
