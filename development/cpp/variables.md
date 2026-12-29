# Variables y tipos

Una variable tiene un tipo fijo, que se decide al compilar:

```cpp
#include <iostream>
#include <string>

int main() {
    int edad = 30;
    double altura = 1.68;
    bool activo = true;
    char inicial = 'A';
    std::string nombre = "Ana";

    std::cout << nombre << " " << inicial << " " << edad << " " << altura << " " << activo << "\n";
}
```

```text
Ana A 30 1.68 1
```

Un `bool` se imprime como 1 o 0. `'A'` es un carácter y `"A"`, un texto.

## Dale siempre un valor

```cpp
int contador;      // valor indeterminado: puede ser cualquier cosa
int total = 0;     // bien
int maximo{100};   // también bien
```

Leer una variable sin valor inicial es un error que el compilador no siempre detecta. Las llaves,
además, impiden perder datos:

```cpp
int main() {
    int entero{3.7};
}
```

```text
error: narrowing conversion of '3.7e+0' from 'double' to 'int'
```

## Tamaños

| Tipo | Bytes habituales | Rango aproximado |
|---|---|---|
| `int` | 4 | ±2 100 millones |
| `long long` | 8 | ±9 trillones |
| `unsigned int` | 4 | de 0 a 4 200 millones |
| `float` | 4 | 7 cifras |
| `double` | 8 | 15 cifras |

Si el tamaño importa, usa `<cstdint>`: `std::int32_t`, `std::uint8_t`, `std::int64_t`.

```cpp
#include <iostream>
#include <limits>

int main() {
    std::cout << sizeof(int) << " " << std::numeric_limits<int>::max() << "\n";
}
```

```text
4 2147483647
```

Pasarse del máximo de un `int` es **comportamiento indefinido**: el programa puede hacer cualquier
cosa. En un tipo `unsigned`, el valor da la vuelta a 0.

## `auto` y `const`

`auto` deduce el tipo a partir del valor. `const` impide cambiarlo después:

```cpp
#include <iostream>

int main() {
    const double iva = 0.21;
    auto precio = 100.0;  // double
    auto unidades = 3;    // int
    std::cout << precio * unidades * (1 + iva) << "\n";
}
```

```text
363
```

Pon `const` a todo lo que no vaya a cambiar: evita errores y ayuda a quien lee.

## Ámbito

Una variable existe desde su declaración hasta la llave que cierra el bloque. Declárala lo más
cerca posible de donde se usa.

Sigue con [Operadores y conversiones](operadores.md).
