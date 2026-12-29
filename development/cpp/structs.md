# Tipos propios: `struct` y `enum class`

Un `struct` reúne datos que van juntos:

```cpp
#include <iostream>
#include <string>
#include <vector>

struct Producto {
    std::string nombre;
    double precio = 0;
    int stock = 0;
};

double valor(const Producto& p) {
    return p.precio * p.stock;
}

int main() {
    Producto raton{"Ratón", 20, 3};
    Producto silla{.nombre = "Silla", .precio = 120};
    silla.stock += 1;

    std::vector<Producto> almacen{raton, silla};
    for (const auto& p : almacen) {
        std::cout << p.nombre << ": " << valor(p) << "\n";
    }
}
```

```text
Ratón: 60
Silla: 120
```

La forma `.nombre = …` es de C++20 y respeta el orden de los campos. No olvides el `;` final del
`struct`.

Asignar un `struct` copia todos sus campos: las dos copias son independientes.

## Desempaquetar

```cpp
#include <iostream>

struct Punto {
    int x;
    int y;
};

int main() {
    Punto p{3, 4};
    auto [x, y] = p;
    std::cout << x * x + y * y << "\n";
}
```

```text
25
```

## `enum class`

Para un valor entre unas pocas opciones con nombre:

```cpp
#include <iostream>
#include <string>

enum class Estado { pendiente, enviado, entregado };

std::string texto(Estado estado) {
    switch (estado) {
        case Estado::pendiente: return "pendiente";
        case Estado::enviado: return "enviado";
        case Estado::entregado: return "entregado";
    }
    return "desconocido";
}

int main() {
    Estado estado = Estado::enviado;
    std::cout << texto(estado) << " " << static_cast<int>(estado) << "\n";
}
```

```text
enviado 1
```

Es mejor que un número o un texto: `Estado::envido` no compila. Además, con `-Wall` el compilador
avisa si el `switch` olvida una opción.

Evita el `enum` sin `class`: sus nombres invaden el resto del programa y se convierten solos en
enteros.

## ¿`struct` o `class`?

Son casi iguales; en un `struct` todo es público por defecto. Por costumbre, `struct` es para
datos simples y `class`, para tipos que protegen sus reglas.

Sigue con [Depurar y activar avisos](depurar.md).
