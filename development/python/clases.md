# Clases en Python

Una clase reúne los datos de algo y lo que sabe hacer. Un objeto es un ejemplar
concreto de esa clase.

```python
class Persona:
    def __init__(self, nombre, nacimiento):
        self.nombre = nombre
        self.nacimiento = nacimiento

    def saludar(self):
        return f"Hola, soy {self.nombre}"

    def edad_en(self, anio):
        return anio - self.nacimiento


ada = Persona("Ada", 1990)
print(ada.saludar())        # Hola, soy Ada
print(ada.edad_en(2020))    # 30
```

- `__init__` se ejecuta al crear el objeto y prepara sus datos.
- `self` es el propio objeto. Se escribe como primer parámetro de cada método, pero no
  se pasa al llamarlo.
- Los nombres de clase van en `MayusculasIniciales`.

## Atributos de clase y de objeto

Lo que se escribe directamente en la clase lo comparten todos los objetos. Los datos de
cada uno se crean en `__init__`.

```python
class Carrito:
    impuesto = 0.5            # compartido

    def __init__(self):
        self.productos = []   # propio de cada carrito


a, b = Carrito(), Carrito()
a.productos.append("camisa")
print(a.productos, b.productos)   # ['camisa'] []
print(b.impuesto)                 # 0.5
```

Una lista escrita como atributo de clase sería la misma para todos: es un error
frecuente.

## Proteger los datos

Python no tiene `private`. Un guion bajo inicial avisa de que algo es interno, y
`@property` permite leerlo como un atributo sin dejar que se cambie directamente.

```python
class Cuenta:
    def __init__(self, titular):
        self.titular = titular
        self._saldo = 0

    @property
    def saldo(self):
        return self._saldo

    def ingresar(self, cantidad):
        if cantidad <= 0:
            raise ValueError("La cantidad debe ser positiva")
        self._saldo += cantidad


cuenta = Cuenta("Ada")
cuenta.ingresar(100)
print(cuenta.saldo)   # 100

try:
    cuenta.saldo = 500
except AttributeError:
    print("El saldo no se puede asignar")
```

## Métodos especiales

Los nombres entre dobles guiones bajos conectan la clase con el lenguaje.

| Método | Se usa en |
|---|---|
| `__str__` | `print(objeto)` y `str(objeto)` |
| `__repr__` | la consola y al depurar |
| `__eq__` | `a == b` |
| `__len__` | `len(objeto)` |
| `__iter__` | `for x in objeto` |

```python
class Lista:
    def __init__(self, *tareas):
        self.tareas = list(tareas)

    def __len__(self):
        return len(self.tareas)

    def __str__(self):
        return ", ".join(self.tareas)


lista = Lista("leer", "practicar")
print(len(lista))   # 2
print(lista)        # leer, practicar
```

## dataclass

Para clases que sobre todo guardan datos, `@dataclass` escribe `__init__`, `__repr__` y
`__eq__` a partir de los campos.

```python
from dataclasses import dataclass, field


@dataclass
class Libro:
    titulo: str
    anio: int
    etiquetas: list[str] = field(default_factory=list)


a = Libro("Dune", 1965)
print(a)                         # Libro(titulo='Dune', anio=1965, etiquetas=[])
print(a == Libro("Dune", 1965))  # True
```

`field(default_factory=list)` crea una lista nueva para cada objeto. Con
`@dataclass(frozen=True)` los campos no se pueden modificar.

## Herencia

La clase hija recibe los métodos de la otra y cambia los que necesite. `super()` llama
a la versión de la clase padre.

```python
class Animal:
    def __init__(self, nombre):
        self.nombre = nombre

    def sonido(self):
        raise NotImplementedError

    def presentar(self):
        return f"{self.nombre} dice {self.sonido()}"


class Perro(Animal):
    def __init__(self, nombre, raza):
        super().__init__(nombre)
        self.raza = raza

    def sonido(self):
        return "guau"


class Gato(Animal):
    def sonido(self):
        return "miau"


for animal in [Perro("Toby", "mestizo"), Gato("Misu")]:
    print(animal.presentar())
# Toby dice guau
# Misu dice miau
```

Hereda solo cuando una cosa **es** la otra. Si una cosa **tiene** otra, guárdala en un
atributo.

En Python tampoco hace falta un padre común para tratar igual a dos objetos: basta con
que tengan el método que se llama (*duck typing*).

## ¿Hace falta una clase?

| Situación | Usa |
|---|---|
| una operación sin datos que recordar | una función |
| datos que van juntos | `@dataclass` |
| datos con reglas y operaciones propias | una clase |

Sigue con [pruebas](pruebas.md).
