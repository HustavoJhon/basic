# Archivos, JSON y CSV en PHP

## Leer y escribir

```php
<?php
$ruta = sys_get_temp_dir() . '/notas.txt';

file_put_contents($ruta, "uno\ndos\n");
file_put_contents($ruta, "tres\n", FILE_APPEND | LOCK_EX);

echo file_get_contents($ruta);
$lineas = file($ruta, FILE_IGNORE_NEW_LINES);
echo count($lineas), "\n"; // 3
unlink($ruta);
```

`FILE_APPEND` añade en vez de sustituir y `LOCK_EX` impide que dos peticiones escriban a la vez.

Estas funciones devuelven `false` si fallan, y el programa continúa. Compruébalo:

```php
<?php
$ruta = '/no/existe.txt';
$texto = is_readable($ruta) ? file_get_contents($ruta) : false;
echo $texto === false ? "no se pudo leer\n" : $texto; // no se pudo leer
```

## Archivos grandes

`file_get_contents` lo carga entero. Con varios gigas, línea a línea:

```php
<?php
$ruta = sys_get_temp_dir() . '/registro.log';
file_put_contents($ruta, "INFO a\nERROR b\nINFO c\nERROR d\n");

$errores = 0;
foreach (new SplFileObject($ruta) as $linea) {
    if (str_starts_with($linea, 'ERROR')) {
        $errores++;
    }
}
echo $errores, "\n"; // 2
unlink($ruta);
```

## JSON

```php
<?php
$datos = ['nombre' => 'Begoña', 'edad' => 36, 'web' => 'https://a.es/b'];

$opciones = JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES;
$json = json_encode($datos, $opciones);
echo $json, "\n"; // {"nombre":"Begoña","edad":36,"web":"https://a.es/b"}

$vuelta = json_decode($json, true, flags: JSON_THROW_ON_ERROR);
echo $vuelta['edad'], "\n"; // 36

try {
    json_decode('{mal}', true, flags: JSON_THROW_ON_ERROR);
} catch (JsonException $error) {
    echo $error->getMessage(), "\n"; // Syntax error
}
```

- El `true` da arreglos; sin él, objetos.
- Sin `JSON_THROW_ON_ERROR`, un JSON roto devuelve `null` en silencio.

## CSV

No lo partas con `explode(',')`: un texto entre comillas puede llevar comas.

```php
<?php
$archivo = fopen('php://memory', 'w+');
foreach ([['producto', 'precio'], ['Mesa, grande', '90']] as $fila) {
    fputcsv($archivo, $fila, escape: '');
}
rewind($archivo);
echo stream_get_contents($archivo);

rewind($archivo);
$cabecera = fgetcsv($archivo, escape: '');
while (($fila = fgetcsv($archivo, escape: '')) !== false) {
    echo array_combine($cabecera, $fila)['producto'], "\n"; // Mesa, grande
}
fclose($archivo);
```

`php://memory` es un archivo en memoria, útil para pruebas.

## Rutas

Una ruta relativa depende de desde dónde se ejecute PHP. Parte siempre del propio archivo:
`__DIR__ . '/datos/config.json'`.

## Error común

Construir una ruta con lo que envía el usuario: `"facturas/$_GET[archivo]"` permite pedir
`../../.env`. Usa un identificador y busca la ruta tú, o como mínimo `basename()`.

Sigue con las [fechas](fechas.md).
