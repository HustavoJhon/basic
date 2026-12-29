# Bucles

| Bucle | Cuándo |
|---|---|
| `for (auto x : coleccion)` | recorrer una colección |
| `for (int i = 0; …)` | contar o necesitar la posición |
| `while` | repetir mientras se cumpla algo |
| `do … while` | igual, pero al menos una vez |

```cpp
#include <iostream>
#include <vector>

int main() {
    std::vector<int> notas{7, 9, 5};

    int suma = 0;
    for (int nota : notas) {
        suma += nota;
    }
    std::cout << suma << "\n";

    for (int i = 0; i < 3; ++i) {
        std::cout << i << ":" << notas[i] << " ";
    }
    std::cout << "\n";
}
```

```text
21
0:7 1:9 2:5
```

## Copia o referencia

```cpp
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::vector<std::string> nombres{"ana", "leo"};
    for (auto& nombre : nombres) {
        nombre += "!";
    }
    for (const auto& nombre : nombres) {
        std::cout << nombre << " ";
    }
    std::cout << "\n";
}
```

```text
ana! leo!
```

| Forma | Efecto |
|---|---|
| `auto x` | copia cada elemento |
| `auto& x` | permite modificarlo |
| `const auto& x` | lo lee sin copiarlo: la opción habitual con textos y objetos |

## `while`

```cpp
#include <iostream>

int main() {
    int n = 6;
    int pasos = 0;
    while (n != 1) {
        n = n % 2 == 0 ? n / 2 : 3 * n + 1;
        ++pasos;
    }
    std::cout << pasos << " pasos\n";
}
```

```text
8 pasos
```

## `break` y `continue`

`break` sale del bucle y `continue` pasa a la vuelta siguiente:

```cpp
#include <iostream>

int main() {
    for (int i = 1; i <= 10; ++i) {
        if (i % 2 == 0) continue;
        if (i > 7) break;
        std::cout << i << " ";
    }
    std::cout << "\n";
}
```

```text
1 3 5 7
```

## Dos errores frecuentes

- **Pasarse por uno**: con `i <= notas.size()` se lee un elemento que no existe. El último es
  `size() - 1`.
- **Contar hacia atrás con `size_t`**: no tiene negativos, así que `i >= 0` siempre se cumple. Usa
  `std::ssize(notas)`, que devuelve un número con signo.

Sigue con [Funciones](funciones.md).
