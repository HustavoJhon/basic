# 2. MVC (Modelo, Vista, Controlador)

## Qué es

Un patrón para organizar aplicaciones con interfaz en tres piezas:

- **Modelo:** los datos y sus reglas.
- **Vista:** lo que ve el usuario. No toma decisiones de negocio.
- **Controlador:** recibe la acción, usa el modelo y elige la vista.

```text
Usuario ──acción──▶ Controlador ──consulta──▶ Modelo
   ▲                     │                      │
   └──────── Vista ◀─────┴────── datos ─────────┘
```

## Cómo funciona en la web

1. El navegador pide `GET /productos/7`.
2. El enrutador llama a `ProductoController`.
3. El controlador pide al modelo el producto 7.
4. El controlador entrega esos datos a la vista.
5. La vista genera el HTML que recibe el navegador.

## Ejemplo en PHP

```php
<?php
// Modelo
class Producto {
    public function __construct(private PDO $db) {}

    public function buscar(int $id): ?array {
        $consulta = $this->db->prepare('SELECT * FROM productos WHERE id = ?');
        $consulta->execute([$id]);
        return $consulta->fetch(PDO::FETCH_ASSOC) ?: null;
    }
}

// Controlador
class ProductoController {
    public function __construct(private Producto $productos) {}

    public function ver(int $id): void {
        $producto = $this->productos->buscar($id);
        if ($producto === null) {
            http_response_code(404);
            return;
        }
        require 'vistas/producto.php';
    }
}
```

```php
<!-- Vista: vistas/producto.php -->
<h1><?= htmlspecialchars($producto['nombre']) ?></h1>
```

En este repositorio hay un proyecto con MVC para practicar:
[template_zay_shop](../development/php/task/template_zay_shop/).

## Variantes

| Patrón | Quién coordina | Dónde se ve |
|---|---|---|
| MVC | Controlador | Laravel, ASP.NET Core MVC, Spring MVC |
| MVP | Presentador, que actualiza la vista | Android clásico |
| MVVM | ViewModel enlazado a la vista | WPF, Android moderno |

## Ventajas e inconvenientes

- **A favor:** separa diseño y lógica, y casi todos los frameworks web lo usan.
- **En contra:** no dice dónde va el negocio complejo, y se acaba acumulando.

## Error común

El «controlador gordo», con cientos de líneas. Mueve las reglas al modelo o a
una capa de servicios y deja que el controlador solo coordine.
