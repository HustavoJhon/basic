# Iteradores

Un iterador señala una posición dentro de un contenedor. Es el pegamento entre los contenedores y
los algoritmos:

```cpp
#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{10, 20, 30};
    for (auto it = datos.begin(); it != datos.end(); ++it) {
        std::cout << *it << " ";
    }
    std::cout << "\n" << *(datos.begin() + 1) << " " << datos.end() - datos.begin() << "\n";
}
```

```text
10 20 30 
20 3
```

`end()` señala **después** del último: no se puede leer. El rango incluye el principio y excluye
el final, y así un contenedor vacío tiene `begin() == end()`.

`for (int x : datos)` es una forma corta de escribir ese primer bucle.

## Trabajar con una parte

```cpp
#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{5, 4, 3, 2, 1};
    std::sort(datos.begin(), datos.begin() + 3);
    for (int x : datos) std::cout << x << " ";
    std::cout << "\n";

    auto it = std::find(datos.begin(), datos.end(), 2);
    if (it != datos.end()) {
        std::cout << "posición " << it - datos.begin() << "\n";
    }
}
```

```text
3 4 5 2 1 
posición 3
```

Los algoritmos devuelven `end()` para decir «no encontrado». Compruébalo siempre antes de usar
`*it`.

## Tipos

| Categoría | Puede | Ejemplo |
|---|---|---|
| de avance | `++` | `std::forward_list` |
| bidireccional | `++`, `--` | `std::map`, `std::set`, `std::list` |
| de acceso aleatorio | `+ n`, `- n`, `[]` | `std::vector`, `std::deque` |

Por eso `std::sort` no funciona con `std::list`, que tiene su propio método `sort()`.

`rbegin()` y `rend()` recorren al revés, y `cbegin()` y `cend()` no permiten modificar.

## Cuándo dejan de valer

| Contenedor | Tras insertar | Tras borrar |
|---|---|---|
| `vector` | todos, si crece | desde el borrado en adelante |
| `map`, `set`, `list` | ninguno | solo el borrado |
| `unordered_map` | todos, si se reorganiza | solo el borrado |

Para borrar mientras recorres un `map`, aprovecha que `erase` devuelve el siguiente:

```cpp
#include <iostream>
#include <map>

int main() {
    std::map<int, char> m{{1, 'a'}, {2, 'b'}, {3, 'c'}, {4, 'd'}};
    for (auto it = m.begin(); it != m.end();) {
        it = it->first % 2 == 0 ? m.erase(it) : std::next(it);
    }
    for (const auto& [k, v] : m) std::cout << k << v << " ";
    std::cout << "\n";
}
```

```text
1a 3c
```

O, más corto, `std::erase_if(m, condicion)`.

Sigue con [Lambdas](lambdas.md).
