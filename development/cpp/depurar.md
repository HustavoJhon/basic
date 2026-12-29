# Depurar y activar avisos

## 1. Que el compilador trabaje por ti

```bash
g++ -std=c++20 -Wall -Wextra -Wpedantic -Wshadow -Wconversion -g -o app app.cpp
```

| Opción | Detecta |
|---|---|
| `-Wall -Wextra` | variables sin usar o sin valor, comparaciones sospechosas |
| `-Wshadow` | una variable que tapa a otra del mismo nombre |
| `-Wconversion` | conversiones que pierden datos |
| `-Werror` | convierte los avisos en errores |

## 2. Analizadores en ejecución

Los *sanitizers* añaden comprobaciones al programa. Detectan fallos que, si no, pasarían
inadvertidos:

```bash
g++ -std=c++20 -g -fsanitize=address,undefined -o app app.cpp
./app
```

Con este programa:

```cpp
#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{1, 2, 3};
    std::cout << datos[3] << "\n";
}
```

```text
ERROR: AddressSanitizer: heap-buffer-overflow on address …
    #1 0x… in main app.cpp:6
```

Sin ellos, imprime un número cualquiera y parece que funciona. Úsalos siempre mientras
desarrollas; hacen el programa más lento, así que no se publican. Los ejercicios de C++ de Code
Lab los llevan activados.

## 3. El depurador

```bash
gdb ./app
```

| Orden | Qué hace |
|---|---|
| `break app.cpp:12` | para en la línea 12 |
| `run` | empieza |
| `next` | ejecuta una línea |
| `step` | entra en la función |
| `print x` | muestra una variable |
| `backtrace` | qué funciones han llevado hasta aquí |
| `continue` | sigue hasta la próxima parada |
| `quit` | sale |

Si un programa se cierra solo, `run` seguido de `backtrace` suele bastar para saber dónde. Los
editores como VS Code o CLion usan el mismo depurador con botones.

## 4. Un método

1. Reproduce el fallo con la entrada más pequeña posible.
2. Lee el mensaje entero, empezando por la primera línea que nombre un archivo tuyo.
3. Formula una hipótesis y compruébala con el depurador o con un `std::cerr`.
4. Corrige la causa, no el síntoma, y añade una prueba para que no vuelva.

## Afirmar lo que debe cumplirse

```cpp
#include <cassert>

double media(double suma, int cantidad) {
    assert(cantidad > 0);
    return suma / cantidad;
}
```

`assert` detiene el programa si la condición es falsa. Desaparece al compilar con `-DNDEBUG`, así
que no la uses para validar datos del usuario.

Sigue con [Pila, montón y tiempo de vida](memoria.md).
