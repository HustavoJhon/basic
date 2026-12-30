# Interfaces, herencia y traits

## Interfaz: un contrato

```php
<?php
interface Pago
{
    public function cobrar(int $centimos): string;
}

final class Tarjeta implements Pago
{
    public function __construct(private readonly string $numero) {}

    public function cobrar(int $centimos): string
    {
        return "tarjeta ****" . substr($this->numero, -4) . ": $centimos";
    }
}

final class Efectivo implements Pago
{
    public function cobrar(int $centimos): string
    {
        return "efectivo: $centimos";
    }
}

function pagar(Pago $medio, int $centimos): string
{
    return $medio->cobrar($centimos);
}

echo pagar(new Tarjeta('4111111111111111'), 500), "\n"; // tarjeta ****1111: 500
echo pagar(new Efectivo(), 500), "\n";                  // efectivo: 500
```

`pagar` acepta cualquier medio, también uno que aún no se ha escrito. Una clase puede cumplir varias
interfaces.

## Clase abstracta: un contrato y parte del trabajo

```php
<?php
abstract class Informe
{
    public function generar(): string
    {
        return $this->titulo() . "\n" . str_repeat('-', 6) . "\n" . $this->cuerpo();
    }

    abstract protected function titulo(): string;
    abstract protected function cuerpo(): string;
}

final class Ventas extends Informe
{
    protected function titulo(): string
    {
        return 'Ventas';
    }

    #[Override]
    protected function cuerpo(): string
    {
        return '12 pedidos';
    }
}

echo (new Ventas())->generar(), "\n";
```

`#[Override]` hace que PHP avise si el método del padre no existe, por ejemplo por una errata.

## Trait: código que se copia

```php
<?php
trait ConFechas
{
    private ?string $creado = null;

    public function marcar(string $fecha): static
    {
        $this->creado = $fecha;
        return $this;
    }

    public function creado(): ?string
    {
        return $this->creado;
    }
}

final class Articulo
{
    use ConFechas;
}

echo (new Articulo())->marcar('2026-03-01')->creado(), "\n"; // 2026-03-01
```

Comparte código entre clases que no son familia. No es un tipo: no se puede pedir «un `ConFechas`»
como parámetro. Con muchos, cuesta saber de dónde sale cada método.

## ¿Cuál elijo?

| Necesito | Uso |
|---|---|
| que varias clases sirvan para lo mismo | interfaz |
| además, compartir un algoritmo con huecos | clase abstracta |
| reutilizar unos métodos sin relación | trait, con moderación |
| aprovechar otra clase | tenerla en una propiedad (**composición**) |

Ante la duda, la última. Heredar une dos clases para siempre.

## self y static

`self` es la clase donde está escrito; `static`, la que se usó al llamar. En una clase pensada para
heredar, `return new static()` crea la hija.

## Error común

Heredar para ahorrar código: `Pedido extends BaseDeDatos`. Un pedido **no es** una base de datos. Si
la frase «A es un B» suena mal, no es herencia.

Sigue con los [enums](enums.md).
