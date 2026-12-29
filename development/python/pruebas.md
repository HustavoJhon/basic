# Pruebas y depuración en Python

Una prueba ejecuta tu código con datos conocidos y comprueba el resultado. Si más
adelante un cambio rompe algo, la prueba avisa.

## unittest

Viene con Python. Cada método que empieza por `test_` es una prueba.

```python
import unittest


def es_mayor_de_edad(edad):
    return edad >= 18


class PruebaEdad(unittest.TestCase):
    def test_mayor(self):
        self.assertTrue(es_mayor_de_edad(20))

    def test_menor(self):
        self.assertFalse(es_mayor_de_edad(15))

    def test_limite(self):
        self.assertTrue(es_mayor_de_edad(18))


if __name__ == "__main__":
    unittest.main()
```

```bash
python3 -m unittest            # ejecuta los archivos test*.py de la carpeta
```

| Comprobación | Pasa si |
|---|---|
| `assertEqual(a, b)` | son iguales |
| `assertTrue(x)`, `assertFalse(x)` | es verdadero o falso |
| `assertGreater(a, b)` | `a` es mayor que `b` |
| `assertAlmostEqual(a, b)` | decimales casi iguales |
| `assertRaises(Error)` | se lanza esa excepción |

## Caja negra y caja de cristal

- **Caja negra**: se prueba según lo que la función promete, sin mirar su código.
  Entradas normales, límites y entradas no válidas.
- **Caja de cristal**: se prueba conociendo el código, para recorrer cada rama y cada
  bucle.

Al corregir un error, escribe primero una prueba que lo reproduzca: así no vuelve sin
que te enteres (prueba de regresión).

## Depurar

1. Reproduce el fallo con el caso más pequeño posible.
2. Piensa qué esperabas y mira los valores reales con `print` o con `breakpoint()`.
3. Divide a la mitad: comprueba un punto intermedio y descarta la parte que está bien.
4. Anota lo que ya has probado.

Sospechosos habituales:

- argumentos en el orden equivocado;
- comparar decimales con `==`;
- usar `is` en lugar de `==`;
- dos variables que apuntan a la misma lista;
- una función que modifica los datos que recibe.

Sigue con [generadores y decoradores](generadores_y_decoradores.md).
