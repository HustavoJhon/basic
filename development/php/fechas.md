# Fechas en PHP

Usa siempre **`DateTimeImmutable`**: cada operación devuelve una fecha nueva. `DateTime` cambia la
original y produce errores difíciles de encontrar.

```php
<?php
$zona = new DateTimeZone('Europe/Madrid');
$inicio = new DateTimeImmutable('2026-01-31 10:00', $zona);

echo $inicio->format('d/m/Y H:i'), "\n";                 // 31/01/2026 10:00
echo $inicio->modify('+10 days')->format('Y-m-d'), "\n"; // 2026-02-10
echo $inicio->format('Y-m-d'), "\n";                     // 2026-01-31
```

## Formatos

| Letra | Es | Ejemplo |
|---|---|---|
| `Y` `m` `d` | año, mes y día | 2026 01 31 |
| `H` `i` `s` | hora, **minutos** y segundos | 10 00 00 |
| `N` | día de la semana, 1 es lunes | 6 |
| `c` | ISO 8601 | 2026-01-31T10:00:00+01:00 |
| `U` | segundos desde 1970 | |

Los minutos son `i`, no `m`. Es el despiste más común.

## Diferencia

```php
<?php
$a = new DateTimeImmutable('2026-01-31');
$b = new DateTimeImmutable('2026-03-02');
echo $a->diff($b)->days, "\n"; // 30
var_dump($a < $b);             // bool(true)
```

`days` es el total. `d` son solo los días sueltos tras contar los meses.

## La trampa de fin de mes

```php
<?php
$enero = new DateTimeImmutable('2026-01-31');
echo $enero->modify('+1 month')->format('Y-m-d'), "\n";                // 2026-03-03
echo $enero->modify('last day of next month')->format('Y-m-d'), "\n";  // 2026-02-28
```

El 31 de febrero no existe y PHP sigue contando. En una suscripción mensual, decide qué hacer y
pruébalo con enero.

## Recorrer días

```php
<?php
$dias = new DatePeriod(
    new DateTimeImmutable('2026-03-02'),
    new DateInterval('P1D'),
    new DateTimeImmutable('2026-03-05'),
);
foreach ($dias as $dia) {
    echo $dia->format('j '), '';
}
echo "\n"; // el último no se incluye
```

## Leer lo que escribe alguien

`new DateTimeImmutable('03/04/2026')` lo entiende a la americana: 4 de marzo. Di el formato:

```php
<?php
function leerFecha(string $texto): ?DateTimeImmutable
{
    $fecha = DateTimeImmutable::createFromFormat('!d/m/Y', $texto);
    return $fecha && $fecha->format('d/m/Y') === $texto ? $fecha : null;
}

echo leerFecha('03/04/2026')?->format('Y-m-d'), "\n"; // 2026-04-03
var_dump(leerFecha('31/02/2026'));                    // NULL
```

El `!` pone la hora a cero. Volver a darle formato y comparar detecta el 31 de febrero, que si no se
convertiría en 3 de marzo.

## Zonas horarias

Guarda en **UTC** y convierte al mostrar:

```php
<?php
$utc = new DateTimeImmutable('2026-07-01 12:00', new DateTimeZone('UTC'));
$lima = $utc->setTimezone(new DateTimeZone('America/Lima'));
echo $lima->format('H:i'), "\n"; // 07:00
```

Una cita futura es la excepción: guarda la hora local y el nombre de la zona, porque un país puede
cambiar su horario.

## Error común

Llamar a `new DateTimeImmutable()` por todo el código. No se puede probar qué pasa «el 29 de
febrero». Recibe la fecha actual como argumento.

Sigue con las [interfaces](interfaces_y_traits.md).
