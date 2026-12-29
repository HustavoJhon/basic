# Funciones en Python

Una función da nombre a un bloque de código para reutilizarlo sin pensar en cómo
funciona por dentro.

```python
def sumar(a, b):
    """Devuelve la suma de dos números."""
    return a + b

print(sumar(2, 3))   # 5
```

El texto entre comillas triples es su documentación; se lee con `help(sumar)`. Una
función sin `return` devuelve `None`.

## Argumentos

```python
def nombre_completo(nombre, apellido, inverso=False):
    if inverso:
        return f"{apellido}, {nombre}"
    return f"{nombre} {apellido}"

print(nombre_completo("Ada", "Lovelace"))                  # por posición
print(nombre_completo("Ada", "Lovelace", inverso=True))    # con valor por defecto
print(nombre_completo(apellido="Lovelace", nombre="Ada"))  # por nombre
```

`*args` recoge los argumentos sobrantes en una tupla y `**kwargs`, los que llevan
nombre, en un diccionario:

```python
def total(*precios, **opciones):
    suma = sum(precios)
    return suma * (1 + opciones.get("impuesto", 0))

print(total(10, 20, 30))                # 60
print(total(100, 100, impuesto=0.5))    # 300.0
```

No uses una lista como valor por defecto: se crea una sola vez y se comparte entre
llamadas. Pon `None` y créala dentro.

## Devolver varios valores

Se devuelve una tupla y se reparte al recibirla.

```python
def extremos(numeros):
    return min(numeros), max(numeros)

menor, mayor = extremos([4, 9, 1])
print(menor, mayor)   # 1 9
```

## Ámbito de las variables

Python busca un nombre en este orden, la regla LEGB:

1. **Local**: dentro de la función.
2. **Enclosing**: en la función que la contiene.
3. **Global**: en el archivo.
4. **Built-in**: los nombres del propio lenguaje, como `print`.

Asignar dentro de una función crea una variable local; la global no cambia.

```python
precio = 100

def aumentar():
    precio = 200
    return precio + 10

print(aumentar())   # 210
print(precio)       # 100
```

## lambda y funciones de orden superior

Una función es un valor: puede guardarse, pasarse a otra o devolverse. `lambda`
escribe en línea una función de una sola expresión.

```python
from functools import reduce

numeros = [1, 2, 3, 4]
print(list(map(lambda n: n * 2, numeros)))         # [2, 4, 6, 8]
print(list(filter(lambda n: n % 2 == 0, numeros))) # [2, 4]
print(reduce(lambda total, n: total + n, numeros)) # 10
```

Para transformar o filtrar listas suele leerse mejor una
[comprensión](colecciones.md). `lambda` encaja muy bien como criterio de orden:

```python
productos = [{"nombre": "camisa", "precio": 100}, {"nombre": "gorra", "precio": 40}]
productos.sort(key=lambda producto: producto["precio"])
print(productos[0]["nombre"])   # gorra
```

## Recursividad

Una función que se llama a sí misma con un problema más pequeño. Necesita un **caso
base** que detenga las llamadas.

```python
def factorial(n):
    if n <= 1:                       # caso base
        return 1
    return n * factorial(n - 1)      # caso general

print(factorial(5))   # 120
```

Python limita la profundidad (1000 llamadas por defecto) y al superarla lanza
`RecursionError`. Si el problema se resuelve igual con un bucle, el bucle suele ser
más rápido.

La versión directa de Fibonacci repite los mismos cálculos una y otra vez. Recordar
los resultados lo soluciona:

```python
from functools import cache

@cache
def fibonacci(n):
    return n if n < 2 else fibonacci(n - 1) + fibonacci(n - 2)

print(fibonacci(50))   # 12586269025
```

Sigue con [colecciones](colecciones.md).
