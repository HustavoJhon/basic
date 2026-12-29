# Módulos y paquetes en Python

- **Módulo**: un archivo `.py`.
- **Paquete**: una carpeta de módulos, normalmente con un `__init__.py`.
- **Dependencia**: un paquete de otra persona, instalado con `pip`.

## Importar

```python
import math
from collections import Counter

print(math.sqrt(16))                      # 4.0
print(Counter("banana").most_common(1))   # [('a', 3)]
```

PEP 8 coloca los `import` al principio del archivo, en tres grupos separados por una
línea en blanco: librería estándar, dependencias externas y módulos propios.

## Un paquete propio

```text
proyecto/
├── main.py
└── tienda/
    ├── __init__.py
    └── precios.py
```

```python
# tienda/precios.py
def con_impuesto(precio, tasa=0.18):
    return round(precio * (1 + tasa), 2)


if __name__ == "__main__":
    print(con_impuesto(100))
```

```python
# main.py
from tienda.precios import con_impuesto

print(con_impuesto(50))
```

`if __name__ == "__main__":` solo se cumple al ejecutar ese archivo directamente. Así
el módulo se puede probar por separado sin que se ejecute al importarlo.
`__init__.py` se ejecuta la primera vez que se importa el paquete y puede estar vacío.

## Módulos estándar que conviene conocer

| Módulo | Para |
|---|---|
| `sys`, `os` | intérprete y sistema operativo |
| `pathlib` | rutas y archivos |
| `datetime`, `time` | fechas y tiempos |
| `random` | valores al azar |
| `re` | expresiones regulares |
| `json`, `csv` | leer y escribir datos |
| `collections`, `functools`, `itertools` | colecciones y funciones |

```python
import re

texto = "Teléfono 311 123 456, código 57"
print(re.findall(r"[0-9]+", texto))   # ['311', '123', '456', '57']
```

## Dependencias con pip

Con el [entorno virtual](primeros_pasos.md) activado:

```bash
pip install requests
pip freeze > requirements.txt        # guardar las versiones exactas
pip install -r requirements.txt      # instalarlas en otro equipo
```

Los paquetes están en [pypi.org](https://pypi.org).

## Ejecutar el proyecto con Docker

Un contenedor fija también la versión de Python, no solo la de las librerías.

```dockerfile
FROM python:3.14-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY . .
CMD ["python", "main.py"]
```

Copiar `requirements.txt` antes que el código permite que Docker reutilice las
dependencias ya instaladas mientras ese archivo no cambie.

Sigue con [excepciones y archivos](excepciones_y_archivos.md).
