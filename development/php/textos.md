# Trabajar con texto en PHP

```php
<?php
$nombre = 'Ada';
echo "Hola, $nombre\n";          // Hola, Ada
echo 'Hola, $nombre', "\n";      // Hola, $nombre
echo "Son {$nombre}s\n";         // Son Adas
echo 'a' . 'b' . "\n";           // ab
```

Las comillas dobles sustituyen variables y entienden `\n`; las simples, no. El punto une textos.

## Bytes y letras

`strlen` cuenta **bytes**. En UTF-8, `ñ` y las vocales con tilde ocupan dos. Para letras están las
funciones `mb_`:

```php
<?php
echo strlen('año'), "\n";               // 4
echo mb_strlen('año'), "\n";            // 3
echo mb_strtoupper('camión'), "\n";     // CAMIÓN
echo mb_substr('camión', 0, 5), "\n";   // camió
```

`substr` puede cortar una letra por la mitad y dejar un símbolo roto.

## Buscar y cambiar

```php
<?php
$ruta = 'fotos/verano/playa.jpg';
var_dump(str_contains($ruta, 'verano'));   // bool(true)
var_dump(str_ends_with($ruta, '.jpg'));    // bool(true)
echo str_replace('/', ' > ', $ruta), "\n"; // fotos > verano > playa.jpg
echo basename($ruta), "\n";                // playa.jpg
echo trim("  hola \n"), "\n";              // hola
```

> `strpos` devuelve la posición, y **0 es una posición válida**. `if (strpos($t, 'a'))` falla cuando
> está al principio. Usa `str_contains`.

## Separar y unir

```php
<?php
$partes = explode(',', 'pan,leche,té');
echo count($partes), "\n";             // 3
echo implode(' y ', $partes), "\n";    // pan y leche y té
```

## Dar formato

```php
<?php
printf("%05.2f %s\n", 3.14159, 'pi');              // 03.14 pi
echo number_format(1234567.891, 2, ',', '.'), "\n"; // 1.234.567,89
echo str_pad('7', 3, '0', STR_PAD_LEFT), "\n";      // 007
```

`sprintf` hace lo mismo que `printf`, pero devuelve el texto en vez de mostrarlo.

## Textos largos

```php
<?php
$nombre = 'Ada';
echo <<<TEXTO
    Hola, $nombre:
      Tu pedido está en camino.
    TEXTO;
echo "\n";
```

La sangría del cierre se descuenta de todas las líneas. Con `<<<'TEXTO'` no se sustituyen variables.

## Expresiones regulares

```php
<?php
if (preg_match('/^(\d{4})-(\d{2})$/', '2026-03', $partes)) {
    echo "Año $partes[1], mes $partes[2]\n";                // Año 2026, mes 03
}
echo preg_replace('/\s+/u', ' ', "uno   dos\n tres"), "\n"; // uno dos tres
```

La `u` final hace que entienda UTF-8.

## Error común

Mostrar en una página un texto que escribió otra persona sin `htmlspecialchars`. Es la puerta del
XSS: se escapa **al mostrar**, no al guardar.

Sigue con los [arreglos](arreglos.md).
