# Algoritmos de la biblioteca estándar

Antes de escribir un bucle, mira si ya existe un algoritmo: se entiende por su nombre y no tiene
errores.

```cpp
#include <algorithm>
#include <iostream>
#include <numeric>
#include <vector>

int main() {
    std::vector<int> v{5, 2, 8, 2, 9};

    std::cout << std::accumulate(v.begin(), v.end(), 0) << "\n";
    std::cout << std::count(v.begin(), v.end(), 2) << "\n";
    std::cout << *std::max_element(v.begin(), v.end()) << "\n";
    std::cout << std::any_of(v.begin(), v.end(), [](int x) { return x > 8; }) << "\n";
}
```

```text
26
2
9
1
```

| Quieres… | Algoritmo |
|---|---|
| sumar o combinar | `accumulate`, `reduce` |
| contar | `count`, `count_if` |
| buscar | `find`, `find_if` |
| comprobar | `any_of`, `all_of`, `none_of` |
| extremos | `min_element`, `max_element`, `minmax_element` |
| ordenar | `sort`, `stable_sort`, `partial_sort` |
| buscar en algo ordenado | `binary_search`, `lower_bound` |
| transformar | `transform` |
| quitar | `std::erase_if` |
| rellenar | `fill`, `iota` |

El tipo del valor inicial de `accumulate` decide el del resultado: con `0` se suma en `int`, y con
`0.0`, en `double`. Pasar `0` con un vector de decimales pierde los decimales.

## Transformar

```cpp
#include <algorithm>
#include <iostream>
#include <iterator>
#include <vector>

int main() {
    std::vector<int> v{1, 2, 3};
    std::vector<int> cuadrados;
    std::transform(v.begin(), v.end(), std::back_inserter(cuadrados), [](int x) { return x * x; });
    for (int x : cuadrados) std::cout << x << " ";
    std::cout << "\n";
}
```

```text
1 4 9
```

`std::back_inserter` añade con `push_back`. Escribir en `cuadrados.begin()` fallaría: el vector
está vacío.

## Ordenar por varios criterios

```cpp
#include <algorithm>
#include <iostream>
#include <string>
#include <tuple>
#include <vector>

struct Alumno {
    std::string nombre;
    int nota;
};

int main() {
    std::vector<Alumno> alumnos{{"Leo", 7}, {"Ana", 9}, {"Eva", 7}};
    std::sort(alumnos.begin(), alumnos.end(), [](const Alumno& a, const Alumno& b) {
        return std::tie(b.nota, a.nombre) < std::tie(a.nota, b.nombre);
    });
    for (const auto& a : alumnos) std::cout << a.nombre << a.nota << " ";
    std::cout << "\n";
}
```

```text
Ana9 Eva7 Leo7
```

De mayor a menor nota y, en los empates, por nombre. El truco es cambiar de lado la `a` y la `b`
en el criterio descendente.

La comparación debe ser **estricta**: usar `<=` en lugar de `<` es comportamiento indefinido.

## Quitar repetidos

```cpp
#include <algorithm>
#include <iostream>
#include <vector>

int main() {
    std::vector<int> v{3, 1, 3, 2, 1};
    std::sort(v.begin(), v.end());
    v.erase(std::unique(v.begin(), v.end()), v.end());
    for (int x : v) std::cout << x << " ";
    std::cout << "\n";
}
```

```text
1 2 3
```

`unique` solo compara vecinos, por eso se ordena antes. Tampoco borra: agrupa los que se quedan y
devuelve dónde acaban.

Sigue con [Ranges y vistas](ranges.md).
