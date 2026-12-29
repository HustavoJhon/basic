# Conceptos

Un concepto (C++20) dice qué debe cumplir el tipo de una plantilla:

```cpp
#include <concepts>
#include <iostream>

template <std::integral T>
T mcd(T a, T b) {
    return b == 0 ? a : mcd(b, a % b);
}

int main() {
    std::cout << mcd(48, 36) << "\n";
}
```

```text
12
```

`mcd(4.5, 3.0)` da un error claro: `double` no cumple `std::integral`. Sin el concepto, el error
hablaría del operador `%` en mitad de tu función.

## Conceptos de la biblioteca

| Concepto | Lo cumplen |
|---|---|
| `std::integral` | enteros |
| `std::floating_point` | `float`, `double` |
| `std::same_as<T, U>` | tipos idénticos |
| `std::convertible_to<T, U>` | `T` se convierte en `U` |
| `std::totally_ordered` | se comparan con `<`, `==`… |
| `std::invocable<F, A>` | `F` se puede llamar con `A` |
| `std::ranges::range` | se pueden recorrer |

## Crear uno

```cpp
#include <concepts>
#include <iostream>
#include <string>

template <typename T>
concept ConNombre = requires(const T& x) {
    { x.nombre() } -> std::convertible_to<std::string>;
};

struct Persona {
    std::string nombre() const { return "Ana"; }
};

void saludar(const ConNombre auto& x) {
    std::cout << "Hola, " << x.nombre() << "\n";
}

int main() {
    saludar(Persona{});
}
```

```text
Hola, Ana
```

`requires` describe lo que debe compilar: aquí, que exista `nombre()` y devuelva algo convertible
en texto. `Persona` no hereda de nada; basta con que cumpla.

`ConNombre auto&` es la forma corta de escribir `template <ConNombre T>`.

## Elegir versión según el tipo

```cpp
#include <concepts>
#include <iostream>

void mostrar(std::integral auto x) { std::cout << "entero " << x << "\n"; }
void mostrar(std::floating_point auto x) { std::cout << "decimal " << x << "\n"; }

int main() {
    mostrar(3);
    mostrar(2.5);
}
```

```text
entero 3
decimal 2.5
```

## Conceptos o herencia

| | Conceptos | Herencia |
|---|---|---|
| Se decide | al compilar | al ejecutar |
| Coste | ninguno | una llamada indirecta |
| Mezclar tipos en una lista | no | sí |

Sigue con [Calcular al compilar](constexpr.md).
