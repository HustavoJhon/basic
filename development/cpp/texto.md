# Texto con `std::string`

```cpp
#include <iostream>
#include <string>

int main() {
    std::string texto = "programar";
    std::cout << texto.size() << " " << texto[0] << " " << texto.back() << "\n";
    std::cout << texto.substr(0, 5) << " " << texto.find("gra") << "\n";

    texto += " bien";
    texto.replace(0, 9, "leer");
    std::cout << texto << "\n";
}
```

```text
9 p r
progr 3
leer bien
```

| Operación | Resultado |
|---|---|
| `a + b`, `a += b` | unir |
| `a == b`, `a < b` | comparar por orden de caracteres |
| `texto.empty()` | si está vacío |
| `texto.find(x)` | posición, o `std::string::npos` si no está |
| `texto.starts_with(x)` y `ends_with(x)` | C++20 |
| `texto.contains(x)` | C++23 |

`substr` recibe la posición inicial y la **longitud**.

## Recorrer y transformar

```cpp
#include <cctype>
#include <iostream>
#include <string>

int main() {
    std::string texto = "Hola 2 Mundos";
    int letras = 0;
    for (char& c : texto) {
        if (std::isalpha(static_cast<unsigned char>(c))) ++letras;
        c = static_cast<char>(std::toupper(static_cast<unsigned char>(c)));
    }
    std::cout << texto << " " << letras << "\n";
}
```

```text
HOLA 2 MUNDOS 10
```

Las funciones de `<cctype>` piden un `unsigned char`: con un `char` negativo el comportamiento es
indefinido.

## Convertir

```cpp
#include <iostream>
#include <string>

int main() {
    int numero = std::stoi("42");
    double decimal = std::stod("3.5");
    std::string texto = std::to_string(numero + 1);
    std::cout << numero + decimal << " " << texto + "!" << "\n";
}
```

```text
45.5 43!
```

Si el texto no es un número, `std::stoi` lanza la excepción `std::invalid_argument`.

## Separar una línea

```cpp
#include <iostream>
#include <sstream>
#include <string>

int main() {
    std::istringstream linea("ana,leo,eva");
    std::string parte;
    while (std::getline(linea, parte, ',')) {
        std::cout << "[" << parte << "]";
    }
    std::cout << "\n";
}
```

```text
[ana][leo][eva]
```

## Tildes y emojis

`std::string` guarda **bytes**, no letras. En UTF-8, la «ñ» ocupa dos:

```cpp
#include <iostream>
#include <string>

int main() {
    std::cout << std::string("año").size() << "\n";
}
```

```text
4
```

Leer, guardar e imprimir funciona. Contar letras, cortar o pasar a mayúsculas texto con tildes
requiere una biblioteca como ICU.

Sigue con [`vector` y `array`](vectores.md).
