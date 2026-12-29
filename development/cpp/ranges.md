# Ranges y vistas

Los *ranges* (C++20) simplifican los algoritmos y permiten encadenar pasos.

## Sin `begin` y `end`

```cpp
#include <algorithm>
#include <iostream>
#include <string>
#include <vector>

struct Alumno {
    std::string nombre;
    int nota;
};

int main() {
    std::vector<Alumno> alumnos{{"Leo", 7}, {"Ana", 9}, {"Eva", 5}};
    std::ranges::sort(alumnos, std::greater{}, &Alumno::nota);
    for (const auto& a : alumnos) std::cout << a.nombre << " ";

    auto it = std::ranges::find(alumnos, "Eva", &Alumno::nombre);
    std::cout << it->nota << "\n";
}
```

```text
Ana Leo Eva 5
```

El último argumento es la **proyección**: qué campo se compara. Sobra la lambda.

## Vistas encadenadas

```cpp
#include <iostream>
#include <ranges>
#include <vector>

int main() {
    std::vector<int> datos{1, 2, 3, 4, 5, 6, 7, 8};

    auto resultado = datos
        | std::views::filter([](int x) { return x % 2 == 0; })
        | std::views::transform([](int x) { return x * x; })
        | std::views::take(3);

    for (int x : resultado) std::cout << x << " ";
    std::cout << "\n";
}
```

```text
4 16 36
```

Se lee de arriba abajo: pares, al cuadrado, los tres primeros.

Una vista es **perezosa**: no calcula nada hasta que se recorre y no copia los datos. Por lo
mismo, no debe sobrevivir al contenedor del que depende.

| Vista | Efecto |
|---|---|
| `filter(f)` | los que cumplen |
| `transform(f)` | cada uno transformado |
| `take(n)`, `drop(n)` | los `n` primeros, o todos menos esos |
| `reverse` | al revés |
| `keys`, `values` | claves o valores de un mapa |
| `iota(a, b)` | números de `a` a `b - 1` |

```cpp
#include <iostream>
#include <map>
#include <ranges>
#include <string>

int main() {
    std::map<std::string, int> stock{{"mesa", 1}, {"silla", 4}};
    for (const auto& nombre : stock | std::views::keys) std::cout << nombre << " ";
    for (int i : std::views::iota(1, 6) | std::views::reverse) std::cout << i << " ";
    std::cout << "\n";
}
```

```text
mesa silla 5 4 3 2 1
```

## Guardar el resultado

En C++20 se construye el vector con los extremos de la vista:

```cpp
#include <iostream>
#include <ranges>
#include <vector>

int main() {
    auto pares = std::views::iota(1, 10) | std::views::filter([](int x) { return x % 2 == 0; });
    std::vector<int> v(pares.begin(), pares.end());
    std::cout << v.size() << "\n";
}
```

```text
4
```

C++23 añade `| std::ranges::to<std::vector>()`.

Sigue con [`optional`, `variant`, `string_view` y `span`](vocabulario.md).
