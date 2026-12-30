# Una API JSON en PHP

Sin framework, para entender qué hacen Laravel o Symfony por ti: un único punto de entrada, un
enrutador, controladores y errores uniformes.

## Un solo punto de entrada

Todas las peticiones llegan a `public/index.php`. El servidor de desarrollo lo hace con
`php -S localhost:8000 public/index.php`; en Nginx, con
`try_files $uri /index.php?$query_string`.

## El código

```php
<?php
declare(strict_types=1);

final class ErrorHttp extends Exception
{
    public function __construct(public readonly int $estado, string $codigo)
    {
        parent::__construct($codigo);
    }
}

final class Enrutador
{
    /** @var list<array{string, string, Closure}> */
    private array $rutas = [];

    public function en(string $metodo, string $patron, Closure $accion): void
    {
        $regex = '#^' . preg_replace('/\{(\w+)\}/', '(?<$1>[^/]+)', $patron) . '$#';
        $this->rutas[] = [$metodo, $regex, $accion];
    }

    /** @return array{int, mixed} */
    public function atender(string $metodo, string $ruta, array $cuerpo = []): array
    {
        $existe = false;
        try {
            foreach ($this->rutas as [$suMetodo, $regex, $accion]) {
                if (!preg_match($regex, $ruta, $partes)) {
                    continue;
                }
                $existe = true;
                if ($suMetodo === $metodo) {
                    $parametros = array_filter($partes, is_string(...), ARRAY_FILTER_USE_KEY);
                    return $accion($cuerpo, ...$parametros);
                }
            }
            throw $existe
                ? new ErrorHttp(405, 'metodo_no_permitido')
                : new ErrorHttp(404, 'ruta_desconocida');
        } catch (ErrorHttp $error) {
            return [$error->estado, ['codigo' => $error->getMessage()]];
        } catch (Throwable $error) {
            error_log((string) $error); // el detalle, solo en el registro
            return [500, ['codigo' => 'error_interno']];
        }
    }
}

final class Notas
{
    public function __construct(private readonly PDO $bd)
    {
        $bd->exec('CREATE TABLE IF NOT EXISTS notas (id INTEGER PRIMARY KEY, texto TEXT NOT NULL)');
    }

    public function crear(array $cuerpo): array
    {
        $texto = $cuerpo['texto'] ?? null;
        if (!is_string($texto) || trim($texto) === '') {
            throw new ErrorHttp(422, 'texto_obligatorio');
        }
        $this->bd->prepare('INSERT INTO notas (texto) VALUES (?)')->execute([trim($texto)]);
        return [201, $this->buscar((int) $this->bd->lastInsertId())];
    }

    public function ver(array $cuerpo, string $id): array
    {
        return [200, $this->buscar((int) $id)];
    }

    private function buscar(int $id): array
    {
        $consulta = $this->bd->prepare('SELECT id, texto FROM notas WHERE id = ?');
        $consulta->execute([$id]);
        return $consulta->fetch() ?: throw new ErrorHttp(404, 'no_encontrada');
    }
}

$bd = new PDO('sqlite::memory:', options: [
    PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
    PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
]);
$notas = new Notas($bd);

$rutas = new Enrutador();
$rutas->en('POST', '/notas', $notas->crear(...));
$rutas->en('GET', '/notas/{id}', $notas->ver(...));

// Probarlo sin servidor
$probar = function (string $metodo, string $ruta, array $cuerpo = []) use ($rutas): void {
    [$estado, $datos] = $rutas->atender($metodo, $ruta, $cuerpo);
    echo $estado, ' ', json_encode($datos, JSON_UNESCAPED_UNICODE), "\n";
};
$probar('POST', '/notas', ['texto' => 'Comprar pan']);
$probar('GET', '/notas/1');
$probar('GET', '/notas/9');
$probar('POST', '/notas');
$probar('DELETE', '/notas/1');
```

```text
201 {"id":1,"texto":"Comprar pan"}
200 {"id":1,"texto":"Comprar pan"}
404 {"codigo":"no_encontrada"}
422 {"codigo":"texto_obligatorio"}
405 {"codigo":"metodo_no_permitido"}
```

## Conectarlo a HTTP

Solo el final cambia. Esto va en `public/index.php`, en lugar de las pruebas:

```text
$ruta   = parse_url($_SERVER['REQUEST_URI'], PHP_URL_PATH);
$cuerpo = json_decode(file_get_contents('php://input'), true) ?? [];

[$estado, $datos] = $rutas->atender($_SERVER['REQUEST_METHOD'], $ruta, $cuerpo);

http_response_code($estado);
header('Content-Type: application/json; charset=utf-8');
echo json_encode($datos, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE);
```

Un JSON **no llega en `$_POST`**: hay que leer `php://input`.

## Lo que se gana con esta forma

- El enrutador no toca `$_SERVER` ni escribe nada: recibe y devuelve valores. Por eso se prueba sin
  levantar un servidor.
- `Notas` recibe la conexión: en las pruebas, SQLite en memoria; en producción, otra.

## Ampliaciones

1. Añade `GET /notas` con [paginación](../api/paginacion.md) y `DELETE /notas/{id}`.
2. Protege las rutas con un token y devuelve 401 si falta.
3. Escribe las [pruebas](pruebas.md) con PHPUnit.
4. Reescríbelo con Slim o Laravel y compara qué te ahorran.
