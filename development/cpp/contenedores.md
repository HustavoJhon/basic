# Contenedores: elegir bien

| Necesitas… | Usa |
|---|---|
| una lista, casi siempre | `std::vector` |
| añadir y quitar por los dos extremos | `std::deque` |
| buscar un valor por su clave | `std::unordered_map` |
| lo mismo, con las claves ordenadas | `std::map` |
| saber si algo está, sin repetidos | `std::unordered_set` o `std::set` |
| el último en llegar sale primero | `std::stack` |
| el primero en llegar sale primero | `std::queue` |
| sacar siempre el mayor | `std::priority_queue` |

## `map`

```cpp
#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> stock{{"silla", 4}, {"mesa", 1}};
    stock["lámpara"] = 7;
    stock["silla"] -= 1;

    for (const auto& [nombre, cantidad] : stock) {
        std::cout << nombre << "=" << cantidad << " ";
    }
    std::cout << "\n" << stock.contains("sofá") << " " << stock.size() << "\n";
}
```

```text
lámpara=7 mesa=1 silla=3 
0 3
```

## Cuidado con `[]`

`stock["sofá"]` **crea** la clave si no existe, con valor 0. Para solo consultar:

```cpp
#include <iostream>
#include <string>
#include <unordered_map>

int main() {
    std::unordered_map<std::string, int> edades{{"Ana", 30}};
    if (auto it = edades.find("Leo"); it != edades.end()) {
        std::cout << it->second << "\n";
    } else {
        std::cout << "no está; hay " << edades.size() << "\n";
    }
}
```

```text
no está; hay 1
```

A cambio, `[]` es perfecto para contar:

```cpp
#include <iostream>
#include <map>
#include <sstream>
#include <string>

int main() {
    std::istringstream texto("el gato y el perro y el pez");
    std::map<std::string, int> veces;
    std::string palabra;
    while (texto >> palabra) ++veces[palabra];
    for (const auto& [p, n] : veces) std::cout << p << ":" << n << " ";
    std::cout << "\n";
}
```

```text
el:3 gato:1 perro:1 pez:1 y:2
```

## `set` y `priority_queue`

```cpp
#include <iostream>
#include <queue>
#include <set>

int main() {
    std::set<int> unicos{5, 1, 5, 3};
    for (int x : unicos) std::cout << x << " ";

    std::priority_queue<int> cola;
    for (int x : {4, 9, 2}) cola.push(x);
    std::cout << "| " << cola.top() << "\n";
}
```

```text
1 3 5 | 9
```

## Coste de cada operación

| | Buscar | Insertar | Orden |
|---|---|---|---|
| `vector` | recorre todo | rápido al final | el de inserción |
| `map`, `set` | log n | log n | por clave |
| `unordered_map`, `unordered_set` | constante de media | constante de media | ninguno |

Con pocos elementos, `vector` suele ganar a todos: sus datos están juntos en memoria, y al
procesador eso le gusta.

Sigue con [Iteradores](iteradores.md).
