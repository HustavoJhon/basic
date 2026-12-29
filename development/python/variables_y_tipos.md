# Variables y tipos en Python

Una variable se crea al asignarle un valor. No se declara su tipo: lo tiene el valor.

```python
nombre = "Ada"      # str
edad = 36           # int
altura = 1.65       # float
activa = True       # bool
nada = None         # ausencia de valor

print(type(edad))   # <class 'int'>
```

Los nombres se escriben en `minusculas_con_guion_bajo`; las constantes, por
convención, en `MAYUSCULAS`.

## Números

```python
print(7 / 2)    # 3.5  división, siempre da float
print(7 // 2)   # 3    división entera
print(7 % 2)    # 1    resto
print(2 ** 5)   # 32   potencia
```

Los decimales se guardan en binario y algunos no tienen representación exacta. Por
eso no se comparan con `==`:

```python
import math

suma = 1.1 + 2.2
print(suma)                      # 3.3000000000000003
print(suma == 3.3)               # False
print(math.isclose(suma, 3.3))   # True
```

## Texto

```python
nombre = "Ada"
apellido = "Lovelace"

print(nombre + " " + apellido)          # concatenar
print(f"Hola, {nombre} {apellido}")     # f-string, lo más legible
print(f"{3.14159:.2f}")                 # 3.14
print("Lace" in apellido)               # False, distingue mayúsculas
print(len(apellido))                    # 8
```

Métodos habituales. Un texto es inmutable: todos devuelven uno nuevo.

| Método | Resultado |
|---|---|
| `lower()`, `upper()`, `title()` | cambia mayúsculas y minúsculas |
| `strip()` | quita espacios de los extremos |
| `replace("a", "e")` | sustituye |
| `split(",")` | separa en una lista |
| `",".join(lista)` | une una lista en un texto |
| `find("x")` | posición, o `-1` si no está |
| `startswith()`, `endswith()` | comprueba el inicio o el final |
| `isdigit()`, `isalpha()` | comprueba si son dígitos o letras |

## Índices y rebanadas

Se cuenta desde 0, y los negativos cuentan desde el final. En una rebanada
`[inicio:fin:paso]` el final no se incluye. Vale igual para listas y tuplas.

```python
texto = "Python"
print(texto[0])      # P
print(texto[-1])     # n
print(texto[0:3])    # Pyt
print(texto[2:])     # thon
print(texto[::2])    # Pto
print(texto[::-1])   # nohtyP
```

## Booleanos

`and`, `or` y `not` combinan condiciones. Se consideran falsos `0`, `""`, `None` y
las colecciones vacías; el resto es verdadero.

```python
edad = 20
socio = False
print(edad >= 18 and not socio)   # True
print(bool([]), bool([0]))        # False True
```

## Conversiones

`input()` siempre devuelve texto, así que para calcular hay que convertirlo.

```python
texto = "42"
print(int(texto) + 1)      # 43
print(float("3.5"))        # 3.5
print(str(42) + "!")       # 42!
```

`int("hola")` produce un `ValueError`. Cómo tratarlo está en
[excepciones y archivos](excepciones_y_archivos.md).

Sigue con [condicionales y bucles](condicionales_y_bucles.md).
