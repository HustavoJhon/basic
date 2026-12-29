# Sobrecarga de operadores

Tus tipos pueden usar `+`, `==` o `<<` como los básicos:

```cpp
#include <iostream>

struct Vector2 {
    double x = 0;
    double y = 0;

    Vector2& operator+=(const Vector2& otro) {
        x += otro.x;
        y += otro.y;
        return *this;
    }

    bool operator==(const Vector2&) const = default;
};

Vector2 operator+(Vector2 a, const Vector2& b) { return a += b; }
Vector2 operator*(const Vector2& v, double k) { return {v.x * k, v.y * k}; }

std::ostream& operator<<(std::ostream& salida, const Vector2& v) {
    return salida << "(" << v.x << ", " << v.y << ")";
}

int main() {
    Vector2 a{1, 2};
    Vector2 b{3, 4};
    std::cout << a + b * 2 << " " << (a == Vector2{1, 2}) << "\n";
}
```

```text
(7, 10) 1
```

| Operador | Dónde | Devuelve |
|---|---|---|
| `+=`, `-=` | dentro de la clase | `*this` por referencia |
| `+`, `-`, `*` | fuera | un objeto nuevo |
| `==` | dentro, con `= default` | `bool` |
| `<<` | fuera | el mismo flujo |
| `[]` | dentro | una referencia al elemento |

Lo habitual es escribir `+=` y definir `+` a partir de él.

## Ordenar con `<=>`

```cpp
#include <compare>
#include <iostream>

struct Version {
    int mayor;
    int menor;
    auto operator<=>(const Version&) const = default;
};

int main() {
    Version a{1, 9};
    Version b{1, 10};
    std::cout << (a < b) << (a >= b) << (a == b) << "\n";
}
```

```text
100
```

Una línea (C++20) crea las seis comparaciones, campo a campo y en orden de declaración.

## Objetos que se llaman como funciones

```cpp
#include <iostream>

class Contador {
public:
    int operator()() { return ++veces_; }

private:
    int veces_ = 0;
};

int main() {
    Contador siguiente;
    siguiente();
    std::cout << siguiente() << "\n";
}
```

```text
2
```

Las [lambdas](lambdas.md) son una forma corta de escribir esto.

## Con moderación

Sobrecarga un operador solo si su significado es evidente. `fecha + 3` puede ser razonable;
`usuario + pedido` no lo es:
escribe un método con nombre.

Sigue con [Herencia y polimorfismo](herencia.md).
