# Semántica de movimiento

Copiar un vector de un millón de elementos duplica su memoria. **Moverlo** solo entrega el bloque
a otro dueño:

```cpp
#include <iostream>
#include <string>
#include <utility>
#include <vector>

int main() {
    std::vector<std::string> a{"uno", "dos", "tres"};

    std::vector<std::string> copia = a;
    std::cout << a.size() << " " << copia.size() << "\n";

    std::vector<std::string> movido = std::move(a);
    std::cout << a.size() << " " << movido.size() << "\n";
}
```

```text
3 3
0 3
```

`std::move` no mueve nada por sí mismo: marca el objeto como «ya no lo necesito». Quien lo recibe
decide si aprovecha su contenido.

Después, el objeto original sigue siendo válido, pero su contenido no está garantizado. Solo
conviene destruirlo o darle un valor nuevo.

## Cuándo ocurre solo

```cpp
#include <iostream>
#include <string>
#include <vector>

std::vector<int> crear() {
    std::vector<int> datos(1000, 7);
    return datos;  // sin copia: no escribas std::move aquí
}

int main() {
    auto datos = crear();
    std::vector<std::string> nombres;
    nombres.push_back(std::string("temporal"));  // los temporales se mueven
    std::cout << datos.size() << " " << nombres[0] << "\n";
}
```

```text
1000 temporal
```

Al devolver una variable local, el compilador evita la copia. Añadir `std::move` lo empeora.

## Guardar un parámetro

Si una función se queda con lo que recibe, pásalo por valor y muévelo:

```cpp
#include <string>
#include <utility>

class Usuario {
public:
    explicit Usuario(std::string nombre) : nombre_{std::move(nombre)} {}

private:
    std::string nombre_;
};
```

Quien llame con un temporal no paga ninguna copia, y quien llame con una variable paga solo una.

## `&&`

`T&&` es una referencia a un temporal o a algo marcado con `std::move`. Con ella se escriben las
operaciones de movimiento:

```cpp
#include <iostream>
#include <utility>

class Bloque {
public:
    explicit Bloque(std::size_t n) : datos_{new int[n]{}}, n_{n} {}
    ~Bloque() { delete[] datos_; }

    Bloque(const Bloque&) = delete;
    Bloque& operator=(const Bloque&) = delete;

    Bloque(Bloque&& otro) noexcept
        : datos_{std::exchange(otro.datos_, nullptr)}, n_{std::exchange(otro.n_, 0)} {}

    Bloque& operator=(Bloque&& otro) noexcept {
        std::swap(datos_, otro.datos_);
        std::swap(n_, otro.n_);
        return *this;
    }

    std::size_t tamano() const { return n_; }

private:
    int* datos_;
    std::size_t n_;
};

int main() {
    Bloque a{100};
    Bloque b = std::move(a);
    std::cout << a.tamano() << " " << b.tamano() << "\n";
}
```

```text
0 100
```

El original queda vacío para que su destructor no libere lo que ya no es suyo. `noexcept` importa:
sin él, `std::vector` copia en lugar de mover al crecer.

En la práctica casi nunca lo escribirás: con un `std::vector<int>` como campo, todo esto sale
gratis.

Sigue con [Sobrecarga de operadores](operadores_propios.md).
