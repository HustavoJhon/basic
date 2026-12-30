# Transformar arreglos en PHP

Además de `foreach`, PHP trae funciones que expresan la intención en una línea.

```php
<?php
$precios = [10, 25, 40];

$conIva = array_map(fn($p) => $p * 1.21, $precios);
$caros  = array_filter($precios, fn($p) => $p > 20);
$total  = array_sum($precios);

echo implode(', ', $conIva), "\n"; // 12.1, 30.25, 48.4
echo json_encode($caros), "\n";    // {"1":25,"2":40}
echo $total, "\n";                 // 75
```

Fíjate en la segunda: `array_filter` **conserva las claves**. Falta el 0 y al convertirlo a JSON deja
de ser una lista. Se renumera con `array_values`:

```php
<?php
$caros = array_values(array_filter([10, 25, 40], fn($p) => $p > 20));
echo json_encode($caros), "\n"; // [25,40]
```

## Tablas de datos

```php
<?php
$usuarios = [
    ['id' => 3, 'nombre' => 'Luis', 'edad' => 30],
    ['id' => 7, 'nombre' => 'Ada', 'edad' => 36],
];

echo implode(', ', array_column($usuarios, 'nombre')), "\n"; // Luis, Ada

$porId = array_column($usuarios, null, 'id');
echo $porId[7]['nombre'], "\n"; // Ada

usort($usuarios, fn($a, $b) => $b['edad'] <=> $a['edad']);
echo $usuarios[0]['nombre'], "\n"; // Ada
```

`<=>` devuelve -1, 0 o 1. Para ordenar por dos campos, compara dos listas:
`[$a['edad'], $a['nombre']] <=> [$b['edad'], $b['nombre']]`.

## Reunir en un solo valor

```php
<?php
$compras = [['tipo' => 'fruta', 'coste' => 3], ['tipo' => 'pan', 'coste' => 2],
            ['tipo' => 'fruta', 'coste' => 4]];

$porTipo = [];
foreach ($compras as ['tipo' => $tipo, 'coste' => $coste]) {
    $porTipo[$tipo] = ($porTipo[$tipo] ?? 0) + $coste;
}
echo json_encode($porTipo), "\n"; // {"fruta":7,"pan":2}
```

Existe `array_reduce`, pero para agrupar un `foreach` suele leerse mejor.

## Unir y repartir

```php
<?php
$base = ['idioma' => 'es', 'tema' => 'claro'];
$suyo = ['tema' => 'oscuro'];
echo json_encode([...$base, ...$suyo]), "\n"; // {"idioma":"es","tema":"oscuro"}

[$primero, , $tercero] = ['a', 'b', 'c'];
echo $primero . $tercero, "\n"; // ac

['idioma' => $idioma] = $base;
echo $idioma, "\n"; // es
```

## Comprobar

| Función | Pregunta |
|---|---|
| `in_array($x, $lista, true)` | ¿está el valor? El `true` compara con `===` |
| `isset($a['x'])` | ¿existe y no es `null`? |
| `array_key_exists('x', $a)` | ¿existe, aunque sea `null`? |
| `array_is_list($a)` | ¿las claves son 0, 1, 2…? |
| `array_find($a, fn)` | el primero que cumple, desde PHP 8.4 |

## Los que cambian el original

`sort`, `usort`, `array_push`, `array_pop` y `shuffle` **modifican** el arreglo que reciben.
`array_map`, `array_filter` y `array_merge` devuelven uno nuevo. Escribir `$x = sort($x)` deja un
`true` en `$x`.

## Error común

Recorrer con `foreach ($lista as &$valor)` y reutilizar `$valor` después: sigue apuntando al último
elemento y lo cambia. Tras el bucle, `unset($valor)`; o mejor, `array_map`.

Sigue con las [funciones anónimas](closures.md).
