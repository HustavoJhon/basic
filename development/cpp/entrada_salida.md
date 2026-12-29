# Entrada y salida

`std::cout` escribe en la salida y `std::cin` lee de la entrada:

```cpp
#include <iostream>
#include <string>

int main() {
    std::string nombre;
    int edad = 0;
    std::cin >> nombre >> edad;
    std::cout << nombre << " cumplirá " << edad + 1 << "\n";
}
```

Con la entrada `Ana 30`:

```text
Ana cumplirá 31
```

`>>` salta los espacios y saltos de línea, y lee **una palabra**.

## Leer una línea entera

```cpp
#include <iostream>
#include <string>

int main() {
    int numero = 0;
    std::string nombre;
    std::cin >> numero;
    std::getline(std::cin >> std::ws, nombre);
    std::cout << "[" << nombre << "]\n";
}
```

```text
[María del Mar]
```

`std::ws` descarta el salto de línea que `>>` dejó pendiente. Sin él, `getline` leería una línea
vacía:
es el tropiezo más común al mezclar los dos.

## Leer hasta el final

Una lectura se puede usar como condición: es falsa cuando no quedan datos o no encajan con el
tipo.

```cpp
#include <iostream>

int main() {
    int suma = 0;
    int valor = 0;
    while (std::cin >> valor) {
        suma += valor;
    }
    std::cout << suma << "\n";
}
```

```text
27
```

## Dar formato

`std::format` (C++20) coloca los valores en los huecos `{}`:

```cpp
#include <format>
#include <iostream>

int main() {
    double precio = 3.14159;
    std::cout << std::format("{:.2f} €\n", precio);
    std::cout << std::format("[{:>6}] [{:<6}] [{:^6}]\n", 42, 42, 42);
    std::cout << std::format("{:05} {:x} {:b}\n", 42, 255, 5);
}
```

```text
3.14 €
[    42] [42    ] [  42  ]
00042 ff 101
```

| Formato | Significa |
|---|---|
| `{:.2f}` | dos decimales |
| `{:>6}` | seis columnas, a la derecha |
| `{:05}` | relleno con ceros |
| `{:x}` y `{:b}` | hexadecimal y binario |

## Errores aparte

`std::cerr` escribe en la salida de errores, que se puede separar de los resultados:
`./programa 2> errores.txt`.

Sigue con [Variables y tipos](variables.md).
