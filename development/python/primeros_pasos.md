# Primeros pasos con Python

Python es un lenguaje interpretado: el programa se ejecuta directamente, sin un paso
de compilación previo.

## Ejecutar código

```bash
python3 --version      # versión instalada
python3                # consola interactiva; se sale con exit()
python3 hola.py        # ejecutar un script
```

```python
print("Hola, mundo")
```

## La indentación forma parte del lenguaje

Los bloques no llevan llaves: los delimita la sangría. La convención son cuatro
espacios, sin mezclarlos con tabuladores.

```python
edad = 20
if edad >= 18:
    print("Mayor de edad")   # dentro del if
print("Fin")                 # fuera del if
```

Una sangría incorrecta produce un `IndentationError`.

## Entornos virtuales

Cada proyecto puede necesitar versiones distintas de la misma librería. Un entorno
virtual las aísla en una carpeta del propio proyecto.

```bash
python3 -m venv .venv              # crear
source .venv/bin/activate          # activar en Linux y macOS
.venv\Scripts\activate             # activar en Windows
which python                       # comprobar cuál se está usando
deactivate                         # salir
```

En Debian y Ubuntu puede hacer falta instalar antes `python3-venv`.

La carpeta `.venv/` no se sube a Git: se puede volver a crear en cualquier momento a
partir de `requirements.txt`.

## El Zen de Python

`import this` muestra los principios del lenguaje. Los que más se notan al escribir:

- Explícito es mejor que implícito.
- Simple es mejor que complejo.
- La legibilidad cuenta.
- Los errores nunca deberían pasar en silencio.

Sigue con [variables y tipos](variables_y_tipos.md).
