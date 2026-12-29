# Generadores y decoradores en Python

## Iteradores

`for` pide los elementos de uno en uno con `next()` hasta que se acaban.

```python
iterador = iter(["pera", "uva"])
print(next(iterador))          # pera
print(next(iterador))          # uva
print(next(iterador, "fin"))   # fin
```

Sin el segundo argumento, `next` lanza `StopIteration` al terminar.

## Generadores

Una función con `yield` entrega un valor, se detiene y continúa desde ahí cuando se le
pide el siguiente.

```python
def cuenta_atras(n):
    while n > 0:
        yield n
        n -= 1


print(list(cuenta_atras(3)))   # [3, 2, 1]
```

Llamarla no ejecuta nada todavía: devuelve un generador. Los valores se calculan al
pedirlos, así que puede no tener final.

```python
from itertools import islice


def fibonacci():
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b


print(list(islice(fibonacci(), 8)))   # [0, 1, 1, 2, 3, 5, 8, 13]
```

### Menos memoria

Una lista guarda todos sus elementos; un generador, solo el estado actual. Con
paréntesis en lugar de corchetes, una comprensión se convierte en generador.

```python
import sys

lista = [n * 2 for n in range(100_000)]
generador = (n * 2 for n in range(100_000))

print(sys.getsizeof(lista) > 1000 * sys.getsizeof(generador))   # True
print(sum(generador) == sum(lista))                             # True
print(sum(generador))                                           # 0
```

El último resultado es 0 porque **un generador solo se recorre una vez**. Si necesitas
los datos de nuevo, crea otro o guárdalos en una lista.

### Encadenar pasos

Cada línea recorre todas las etapas antes de leer la siguiente. Con un archivo grande
funciona igual, sin cargarlo entero.

```python
def limpiar(lineas):
    for linea in lineas:
        linea = linea.strip()
        if linea:
            yield linea


def errores(lineas):
    for linea in lineas:
        if linea.startswith("ERROR"):
            yield linea


registro = ["INFO inicio\n", "\n", "ERROR disco\n", "ERROR red\n"]
print(list(errores(limpiar(registro))))   # ['ERROR disco', 'ERROR red']
```

`yield from otro` entrega uno a uno los valores de otro iterable.

## Decoradores

Un decorador recibe una función y devuelve otra que añade algo antes o después. Así se
registra, se mide o se comprueba sin tocar la función original.

```python
from functools import wraps


def registrar(funcion):
    @wraps(funcion)
    def envoltura(*args, **kwargs):
        print("Llamando a", funcion.__name__)
        return funcion(*args, **kwargs)
    return envoltura


@registrar
def sumar(a, b):
    return a + b


print(sumar(2, 3))      # Llamando a sumar, 5
print(sumar.__name__)   # sumar
```

`@registrar` equivale a escribir `sumar = registrar(sumar)`. `@wraps` conserva el
nombre y la documentación de la función original.

### Con parámetros

Hace falta un nivel más: una función que recibe los parámetros y devuelve el decorador.

```python
from functools import wraps


def reintentar(veces):
    def decorador(funcion):
        @wraps(funcion)
        def envoltura(*args, **kwargs):
            for intento in range(1, veces + 1):
                try:
                    return funcion(*args, **kwargs)
                except ConnectionError:
                    print("Falló el intento", intento)
                    if intento == veces:
                        raise
        return envoltura
    return decorador


respuestas = iter([False, True])


@reintentar(veces=3)
def descargar():
    if not next(respuestas):
        raise ConnectionError
    return "datos"


print(descargar())   # Falló el intento 1, datos
```

### Decoradores que ya existen

| Decorador | Efecto |
|---|---|
| `@property` | un método se lee como un atributo |
| `@staticmethod` | método que no usa el objeto |
| `@classmethod` | recibe la clase en lugar del objeto |
| `@dataclass` | genera los métodos básicos de una clase |
| `@functools.cache` | recuerda los resultados ya calculados |
| `@app.get("/")` | en FastAPI, asocia una función a una ruta |

## Gestores de contexto propios

`@contextmanager` une las dos ideas: lo anterior a `yield` se ejecuta al entrar en el
`with` y lo posterior, al salir.

```python
from contextlib import contextmanager


@contextmanager
def seccion(nombre):
    print("Abriendo", nombre)
    try:
        yield nombre.upper()
    finally:
        print("Cerrando", nombre)


with seccion("informe") as titulo:
    print(titulo)
# Abriendo informe
# INFORME
# Cerrando informe
```

El `finally` asegura el cierre aunque algo falle dentro del bloque.

Sigue con [asyncio](asyncio.md).
