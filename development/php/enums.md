# Enums y clases de solo lectura

## El problema

Un estado guardado como texto acepta cualquier cosa: `'pagado'`, `'Pagado'`, `'pagdo'`. Un **enum**
limita los valores posibles y PHP lo comprueba.

```php
<?php
enum Estado: string
{
    case Pendiente = 'pendiente';
    case Pagado = 'pagado';
    case Enviado = 'enviado';

    public function etiqueta(): string
    {
        return match ($this) {
            self::Pendiente => 'Esperando el pago',
            self::Pagado => 'Preparando',
            self::Enviado => 'En camino',
        };
    }

    public function puedePasarA(self $otro): bool
    {
        return match ($this) {
            self::Pendiente => $otro === self::Pagado,
            self::Pagado => $otro === self::Enviado,
            self::Enviado => false,
        };
    }
}

$estado = Estado::Pagado;
echo $estado->value, "\n";                             // pagado
echo $estado->etiqueta(), "\n";                        // Preparando
var_dump($estado->puedePasarA(Estado::Pendiente));     // bool(false)
echo count(Estado::cases()), "\n";                     // 3
```

`: string` le da un valor para guardarlo en la base de datos. Sin él es un enum **puro**.

Un `match` sin `default` falla si aparece un caso nuevo que olvidaste tratar. Es una ventaja: avisa
donde toca cambiar algo.

## Desde un texto

```php
<?php
enum Talla: string
{
    case Pequena = 'S';
    case Grande = 'L';
}

echo Talla::from('S')->name, "\n";    // Pequena
var_dump(Talla::tryFrom('XXL'));      // NULL
try {
    Talla::from('XXL');
} catch (ValueError $error) {
    echo $error->getMessage(), "\n";  // "XXL" is not a valid backing value for enum Talla
}
```

`from` para datos en los que confías; `tryFrom`, para lo que envía el usuario.

## Objetos que no cambian

```php
<?php
final readonly class Dinero
{
    public function __construct(public int $centimos, public string $moneda)
    {
        if ($centimos < 0) {
            throw new InvalidArgumentException('No puede ser negativo');
        }
    }

    public function sumar(self $otro): self
    {
        if ($otro->moneda !== $this->moneda) {
            throw new InvalidArgumentException('Monedas distintas');
        }
        return new self($this->centimos + $otro->centimos, $this->moneda);
    }
}

$total = (new Dinero(1050, 'EUR'))->sumar(new Dinero(250, 'EUR'));
echo $total->centimos, "\n"; // 1300
try {
    $total->centimos = 0;
} catch (Error $error) {
    echo $error->getMessage(), "\n"; // Cannot modify readonly property Dinero::$centimos
}
```

`public` en el constructor declara y rellena la propiedad a la vez. `readonly` impide cambiarla
después: si el objeto se creó, es válido para siempre.

## Comparar

`===` entre enums funciona, porque cada caso existe una sola vez. Entre objetos pregunta si son **el
mismo**; para comparar el contenido, `==`.

## Error común

Usar decimales para dinero: `0.1 + 0.2` no es `0.3`. Trabaja en céntimos, con enteros.

Sigue con [Composer](composer.md).
