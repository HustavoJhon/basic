# `vector` y `array`

`std::vector` es una lista que crece. Es el contenedor que usarás casi siempre:

```cpp
#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{5, 3, 8};
    datos.push_back(1);
    datos.pop_back();
    datos.insert(datos.begin() + 1, 9);
    datos.erase(datos.begin());

    for (int x : datos) std::cout << x << " ";
    std::cout << "| " << datos.size() << " " << datos.front() << " " << datos.back() << "\n";
}
```

```text
9 3 8 | 3 9 8
```

| Operación | Coste |
|---|---|
| `datos[i]` | inmediato |
| `push_back`, `pop_back` | inmediato |
| `insert` o `erase` al principio | desplaza todos los demás |

## `[]` no comprueba nada

`datos[10]` en un vector de tres elementos es comportamiento indefinido: puede dar un valor
cualquiera o cerrar el programa. `at` sí lo comprueba:

```cpp
#include <iostream>
#include <stdexcept>
#include <vector>

int main() {
    std::vector<int> datos{5, 3, 8};
    try {
        std::cout << datos.at(10) << "\n";
    } catch (const std::out_of_range&) {
        std::cout << "esa posición no existe\n";
    }
}
```

```text
esa posición no existe
```

## Crear con un tamaño

```cpp
std::vector<int> ceros(5);        // 0 0 0 0 0
std::vector<int> nueves(3, 9);    // 9 9 9
std::vector<int> dos{3, 9};       // 3 9: ¡con llaves son los elementos!
std::vector<std::vector<int>> tabla(2, std::vector<int>(3, 0));  // 2 filas y 3 columnas
```

Se accede con `tabla[fila][columna]`.

## Tamaño y capacidad

Cuando se llena, un vector reserva un bloque mayor y traslada sus elementos. Si sabes cuántos
habrá, resérvalos antes con `datos.reserve(1000)`.

Al trasladarse, las referencias e iteradores a sus elementos dejan de valer. No guardes una
referencia a `datos[0]` si después vas a añadir elementos.

## `std::array`

Tamaño fijo, conocido al compilar:

```cpp
#include <array>
#include <iostream>

int main() {
    std::array<int, 7> dias{};
    dias[2] = 4;
    std::cout << dias.size() << " " << dias[2] << " " << dias[6] << "\n";
}
```

```text
7 4 0
```

Prefiérelo al array heredado de C, `int dias[7]`, que olvida su tamaño al pasarlo a una función.

Sigue con [Tipos propios: `struct` y `enum class`](structs.md).
