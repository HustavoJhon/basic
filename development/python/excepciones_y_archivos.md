# Excepciones y archivos en Python

Cuando algo falla, Python lanza una excepción. Si nadie la trata, el programa termina
mostrando el error.

## try, except, else y finally

```python
def dividir(a, b):
    try:
        resultado = a / b
    except ZeroDivisionError as error:
        print("Error:", error)
        return None
    else:
        return resultado       # solo si no hubo error
    finally:
        print("Fin")           # siempre

print(dividir(6, 2))   # Fin y 3.0
print(dividir(1, 0))   # Error: division by zero, Fin y None
```

Captura la excepción concreta que esperas. Un `except Exception` general puede
esconder errores que no tenías previstos.

| Excepción | Cuándo aparece |
|---|---|
| `ValueError` | tipo correcto, valor no válido: `int("hola")` |
| `TypeError` | tipos incompatibles: `"a" + 1` |
| `KeyError` | la clave no está en el diccionario |
| `IndexError` | la posición no existe |
| `NameError` | la variable no existe |
| `ZeroDivisionError` | división entre cero |
| `FileNotFoundError` | el archivo no existe |
| `ImportError` | no se puede importar un módulo |

## Lanzar excepciones propias

```python
class EdadNoValida(ValueError):
    pass

def registrar(edad):
    if edad < 18:
        raise EdadNoValida("No se permiten menores de edad")
    return "registrado"

try:
    registrar(10)
except EdadNoValida as error:
    print(error)   # No se permiten menores de edad
```

## Pedir perdón o pedir permiso

En Python es habitual intentar la operación y tratar el fallo (EAFP), en vez de
comprobar antes todas las condiciones (LBYL).

```python
paises = {"pe": "Perú"}

def buscar(codigo):
    try:
        return paises[codigo]
    except KeyError:
        return None

print(buscar("pe"), buscar("xx"))   # Perú None
```

## assert

Comprueba algo que debería ser siempre cierto y, si no lo es, lanza
`AssertionError`. Sirve para detectar errores de programación, no para validar datos
del usuario: al ejecutar con `python -O` las comprobaciones desaparecen.

```python
def media(numeros):
    assert len(numeros) > 0, "La lista no puede estar vacía"
    return sum(numeros) / len(numeros)

print(media([4, 6]))   # 5.0
```

## Leer y escribir archivos

`with` cierra el archivo al salir del bloque, también si hay un error.

```python
with open("notas.txt", "w", encoding="utf-8") as archivo:
    archivo.write("línea 1\n")
    archivo.write("línea 2\n")

with open("notas.txt", encoding="utf-8") as archivo:
    for linea in archivo:
        print(linea.rstrip())
```

| Modo | Efecto |
|---|---|
| `r` | leer; falla si no existe (por defecto) |
| `w` | escribir; **borra** el contenido anterior |
| `a` | añadir al final |
| `r+` | leer y escribir sin borrar |
| `w+` | leer y escribir; **borra** el contenido anterior |
| `b` | se suma a los anteriores para datos binarios: `rb`, `wb` |

## CSV

`DictReader` usa la primera fila como claves de cada registro.

```python
import csv

with open("paises.csv", "w", newline="", encoding="utf-8") as archivo:
    escritor = csv.writer(archivo)
    escritor.writerow(["pais", "poblacion"])
    escritor.writerow(["Perú", 34])

with open("paises.csv", newline="", encoding="utf-8") as archivo:
    for fila in csv.DictReader(archivo):
        print(fila["pais"], int(fila["poblacion"]))   # Perú 34
```

Todos los valores llegan como texto, así que los números hay que convertirlos.

Sigue con [pruebas](pruebas.md).
