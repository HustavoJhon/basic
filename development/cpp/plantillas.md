# Plantillas

Una plantilla es una función o clase escrita para cualquier tipo:

```cpp
#include <iostream>
#include <string>

template <typename T>
T mayor(T a, T b) {
    return a < b ? b : a;
}

int main() {
    std::cout << mayor(3, 7) << " " << mayor(2.5, 1.5) << " " << mayor<std::string>("ana", "leo") << "\n";
}
```

```text
7 2.5 leo
```

El compilador crea una versión para cada tipo que uses. No hay coste al ejecutar; a cambio, tarda
más en compilar.

`mayor(3, 2.5)` no compila, porque `T` sería a la vez `int` y `double`. Se resuelve con
`mayor<double>(3, 2.5)`.

## Clases plantilla

```cpp
#include <iostream>
#include <stdexcept>
#include <utility>
#include <vector>

template <typename T>
class Pila {
public:
    void apilar(T valor) { datos_.push_back(std::move(valor)); }

    T desapilar() {
        if (datos_.empty()) throw std::out_of_range("pila vacía");
        T valor = std::move(datos_.back());
        datos_.pop_back();
        return valor;
    }

    bool vacia() const { return datos_.empty(); }

private:
    std::vector<T> datos_;
};

int main() {
    Pila<char> pila;
    for (char c : {'a', 'b', 'c'}) pila.apilar(c);
    while (!pila.vacia()) std::cout << pila.desapilar();
    std::cout << "\n";
}
```

```text
cba
```

Así están hechos `std::vector<T>` y `std::map<K, V>`.

## Parámetros que son valores

```cpp
#include <iostream>

template <typename T, std::size_t N>
std::size_t longitud(const T (&)[N]) {
    return N;
}

int main() {
    int datos[]{4, 5, 6};
    std::cout << longitud(datos) << "\n";
}
```

```text
3
```

`std::array<int, 7>` usa la misma idea.

## Número variable de argumentos

```cpp
#include <iostream>

template <typename... Ts>
auto sumar(Ts... valores) {
    return (valores + ... + 0);
}

int main() {
    std::cout << sumar(1, 2, 3) << " " << sumar() << "\n";
}
```

```text
6 0
```

`(valores + ...)` se llama *expresión de plegado*: repite el operador entre todos los argumentos.

## Las plantillas van en la cabecera

El compilador necesita ver el código completo para crear cada versión. Defínelas en el `.h`: si
las dejas en un `.cpp`, obtendrás un error de enlazado, `undefined reference`.

## Consejo

Escribe primero la función para un tipo concreto y conviértela en plantilla cuando aparezca el
segundo.

Sigue con [Conceptos](conceptos.md).
