# Calcular al compilar

`constexpr` permite que el compilador haga el cálculo y guarde solo el resultado:

```cpp
#include <array>
#include <iostream>

constexpr int cuadrado(int x) { return x * x; }

int main() {
    constexpr int lado = 4;
    std::array<int, cuadrado(lado)> tablero{};
    static_assert(cuadrado(5) == 25);
    std::cout << tablero.size() << "\n";
}
```

```text
16
```

| Palabra | Significa |
|---|---|
| `const` | no cambia después de crearse |
| `constexpr` en una variable | su valor se conoce al compilar |
| `constexpr` en una función | **puede** ejecutarse al compilar |
| `consteval` | **debe** ejecutarse al compilar |
| `static_assert` | comprueba algo al compilar |

Una función `constexpr` también vale para datos normales: entonces se ejecuta en su momento.

## Una tabla ya calculada

```cpp
#include <array>
#include <iostream>

constexpr auto crear_tabla() {
    std::array<int, 10> tabla{};
    for (int i = 0; i < 10; ++i) tabla[i] = i * i * i;
    return tabla;
}

constexpr auto cubos = crear_tabla();
static_assert(cubos[3] == 27);

int main() {
    std::cout << cubos[9] << "\n";
}
```

```text
729
```

El programa arranca con la tabla hecha.

## Errores antes de ejecutar

En un cálculo al compilar no se permite el comportamiento indefinido: salirse de un array o
desbordar un `int` **no compila**.

```cpp
constexpr int tercero() {
    int datos[2]{1, 2};
    return datos[2];
}

static_assert(tercero() == 0);
```

Es una buena forma de probar funciones pequeñas: escribe sus casos como `static_assert`.

## `if constexpr`

Elige una rama según el tipo; la otra ni se compila:

```cpp
#include <iostream>
#include <string>
#include <type_traits>

template <typename T>
std::string a_texto(const T& valor) {
    if constexpr (std::is_arithmetic_v<T>) {
        return std::to_string(valor);
    } else {
        return std::string(valor);
    }
}

int main() {
    std::cout << a_texto(42) << " " << a_texto("hola") << "\n";
}
```

```text
42 hola
```

Con un `if` normal fallaría, porque `std::to_string("hola")` no existe.

## Constantes sin `#define`

Usa `constexpr double iva = 0.21;` en lugar de `#define IVA 0.21`. Tiene tipo y ámbito, y el
depurador lo conoce.

Sigue con [Errores y excepciones](excepciones.md).
