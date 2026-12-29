# Primeros pasos en C++

C++ se compila: un programa, el **compilador**, traduce tu código a instrucciones del procesador.
No hay intérprete ni recolector de basura, así que es rápido y tú decides cómo se usa la memoria.
Se emplea en videojuegos, navegadores, bases de datos, robótica y sistemas operativos.

## Instalar un compilador

| Sistema | Orden |
|---|---|
| Debian, Ubuntu | `sudo apt install g++ gdb cmake` |
| Fedora | `sudo dnf install gcc-c++ gdb cmake` |
| Arch | `sudo pacman -S gcc gdb cmake` |
| macOS | `xcode-select --install` |
| Windows | Visual Studio con «Desarrollo para el escritorio con C++», o WSL |

## El primer programa

Guárdalo como `hola.cpp`:

```cpp
#include <iostream>

int main() {
    std::cout << "Hola, C++\n";
}
```

```bash
g++ -std=c++20 -Wall -Wextra -o hola hola.cpp
./hola
```

```text
Hola, C++
```

| Parte | Qué hace |
|---|---|
| `#include <iostream>` | trae las herramientas de entrada y salida |
| `int main()` | la función por la que empieza el programa |
| `std::` | todo lo de la biblioteca estándar lleva este prefijo |
| `<<` | envía un valor a la salida |
| `\n` | salto de línea |

`main` devuelve 0 si no se indica otra cosa, y para el sistema 0 significa que todo fue bien.

## Las opciones del compilador

| Opción | Para qué |
|---|---|
| `-std=c++20` | elige la versión del lenguaje |
| `-Wall -Wextra` | activa los avisos: **úsalos siempre** |
| `-g` | guarda información para el depurador |
| `-O2` | optimiza la versión que vas a publicar |
| `-o nombre` | nombre del ejecutable |

Un aviso no impide compilar, pero casi siempre señala un error real.

## Leer un error

```cpp
#include <iostream>

int main() {
    std::cout << "Hola"
}
```

```text
hola.cpp:4:24: error: expected ';' before '}' token
```

Primero va el archivo, la línea y la columna. Corrige siempre el **primer** error: los demás
suelen ser consecuencia de él.

## ¿`using namespace std`?

Verás ejemplos con esa línea para no escribir `std::`. En un programa pequeño no pasa nada, pero
mezcla miles de nombres con los tuyos. En estos apuntes se escribe `std::`.

Sigue con [Entrada y salida](entrada_salida.md).
