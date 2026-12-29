# Condicionales y bucles en Python

## if, elif y else

```python
nota = 15
if nota >= 18:
    print("Excelente")
elif nota >= 11:
    print("Aprobado")      # Aprobado
else:
    print("Desaprobado")
```

Para elegir entre dos valores basta una línea:

```python
edad = 20
print("mayor" if edad >= 18 else "menor")   # mayor
```

### Ejemplo: piedra, papel o tijera

Una tabla con lo que gana a qué evita anidar un `if` por cada combinación.

```python
GANA_A = {"piedra": "tijera", "papel": "piedra", "tijera": "papel"}

def resultado(usuario, computadora):
    if usuario == computadora:
        return "empate"
    if GANA_A[usuario] == computadora:
        return "ganas"
    return "pierdes"

print(resultado("papel", "piedra"))    # ganas
print(resultado("papel", "tijera"))    # pierdes
```

## for

Recorre los elementos de cualquier iterable: lista, texto, diccionario, rango…

```python
for fruta in ["pera", "uva"]:
    print(fruta)

for posicion, fruta in enumerate(["pera", "uva"], start=1):
    print(posicion, fruta)
```

`range(inicio, fin, paso)` genera números sin incluir el final:

```python
print(list(range(5)))          # [0, 1, 2, 3, 4]
print(list(range(2, 10, 2)))   # [2, 4, 6, 8]
```

## while

Repite mientras se cumpla la condición. Algo dentro del bucle tiene que acercarla a
ser falsa; si no, no termina nunca.

```python
intentos = 3
while intentos > 0:
    print("Quedan", intentos)
    intentos -= 1
```

| Usa | Cuando |
|---|---|
| `for` | hay una colección o un número conocido de vueltas |
| `while` | no se sabe cuántas vueltas harán falta |

## break y continue

`break` sale del bucle; `continue` pasa a la vuelta siguiente.

```python
for numero in range(1, 10):
    if numero % 2 == 0:
        continue
    if numero > 5:
        break
    print(numero)   # 1, 3, 5
```

## Bucles anidados

El interior se completa en cada vuelta del exterior.

```python
tabla = [[56, 34, 1], [12, 4, 5], [9, 4, 3]]
for fila in tabla:
    for valor in fila:
        print(valor, end=" ")   # 56 34 1 12 4 5 9 4 3
```

## Ejemplo: búsqueda binaria

En una lista **ordenada**, cada vuelta descarta la mitad de lo que queda.

```python
def buscar(numeros, objetivo):
    bajo, alto = 0, len(numeros) - 1
    while bajo <= alto:
        medio = (bajo + alto) // 2
        if numeros[medio] == objetivo:
            return medio
        if numeros[medio] < objetivo:
            bajo = medio + 1
        else:
            alto = medio - 1
    return -1

print(buscar([1, 3, 5, 8, 13, 21], 13))   # 4
print(buscar([1, 3, 5, 8, 13, 21], 7))    # -1
```

Sigue con [funciones](funciones.md).
