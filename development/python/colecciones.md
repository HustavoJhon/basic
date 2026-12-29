# Listas, tuplas, diccionarios y conjuntos en Python

| Colección | Se escribe | Orden | Modificable | Para |
|---|---|---|---|---|
| Lista | `[1, 2]` | sí | sí | una secuencia que cambia |
| Tupla | `(1, 2)` | sí | no | datos fijos que van juntos |
| Diccionario | `{"a": 1}` | de inserción | sí | buscar un valor por su clave |
| Conjunto | `{1, 2}` | no | sí | elementos sin repetir |

## Listas

```python
numeros = [3, 1, 2]
numeros.append(5)        # añade al final
numeros.insert(0, 9)     # añade en una posición
numeros.remove(1)        # quita la primera aparición de ese valor
ultimo = numeros.pop()   # quita y devuelve el último
numeros.sort()           # ordena la propia lista
print(numeros, ultimo)   # [2, 3, 9] 5
```

Otros métodos: `extend(lista)`, `count(valor)`, `index(valor)`, `reverse()` y
`clear()`.

### Copiar no es asignar

Con `b = a` hay una sola lista con dos nombres. Para tener otra hay que copiarla.

```python
a = [1, 2]
b = a
c = a.copy()   # también list(a) o a[:]
a.append(3)
print(b)       # [1, 2, 3]
print(c)       # [1, 2]
```

La copia es superficial: si dentro hay listas o diccionarios, se comparten. Para
duplicarlo todo está `copy.deepcopy`.

## Tuplas

No se pueden modificar, lo que protege los datos de cambios accidentales. Se suelen
desempaquetar en variables.

```python
punto = (4, 7)
x, y = punto
primero, *resto = [1, 2, 3]
print(x, y, resto)   # 4 7 [2, 3]
```

## Diccionarios

Parejas clave–valor. Las claves deben ser inmutables: textos, números o tuplas.

```python
persona = {"nombre": "Ada", "edad": 36}

persona["ciudad"] = "Londres"          # añade o cambia
print(persona["nombre"])               # Ada
print(persona.get("telefono"))         # None
print(persona.get("telefono", "—"))    # —
print("edad" in persona)               # True

for clave, valor in persona.items():
    print(clave, valor)

del persona["edad"]
```

`persona["telefono"]` produce un `KeyError` si la clave no existe; `get` devuelve
`None` o el valor que se le indique. `keys()` recorre las claves y `values()`, los
valores.

## Conjuntos

Eliminan duplicados y permiten operaciones entre grupos.

```python
a = {"col", "mex", "bol"}
b = {"per", "bol"}

print(sorted(a | b))   # unión: ['bol', 'col', 'mex', 'per']
print(a & b)           # intersección: {'bol'}
print(sorted(a - b))   # diferencia: ['col', 'mex']
print(sorted(a ^ b))   # en uno solo: ['col', 'mex', 'per']

print(len(set([1, 2, 2, 3])))   # 3
```

`remove` falla si el elemento no está; `discard` no. Un conjunto vacío se crea con
`set()`, porque `{}` es un diccionario.

## Comprensiones

Crean una colección a partir de otra: `[expresión for elemento in iterable if condición]`.

```python
pares = [n * 2 for n in range(1, 11) if n % 2 == 0]
print(pares)       # [4, 8, 12, 16, 20]

nombres = ["Ana", "Luis"]
edades = [25, 31]
print({nombre: edad for nombre, edad in zip(nombres, edades)})
# {'Ana': 25, 'Luis': 31}

print({letra for letra in "banana"} == {"a", "b", "n"})   # True
```

## Transformar sin modificar el original

Al procesar una lista de diccionarios es fácil cambiar los originales sin querer.
Devolver un diccionario nuevo lo evita:

```python
def con_impuesto(producto):
    return {**producto, "impuesto": producto["precio"] * 0.5}

productos = [{"nombre": "camisa", "precio": 100}]
nuevos = [con_impuesto(producto) for producto in productos]

print(nuevos[0]["impuesto"])         # 50.0
print("impuesto" in productos[0])    # False
```

Sigue con [módulos y paquetes](modulos_y_paquetes.md).
