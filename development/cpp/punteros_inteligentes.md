# Punteros inteligentes

Son objetos que se comportan como un puntero y liberan la memoria solos. Están en `<memory>`.

## `unique_ptr`: un solo dueño

```cpp
#include <iostream>
#include <memory>
#include <string>

struct Jugador {
    std::string nombre;
    ~Jugador() { std::cout << nombre << " sale\n"; }
};

int main() {
    auto ana = std::make_unique<Jugador>("Ana");
    std::cout << ana->nombre << "\n";

    std::unique_ptr<Jugador> otro = std::move(ana);  // cambia de dueño
    std::cout << (ana == nullptr) << "\n";
}
```

```text
Ana
1
Ana sale
```

No se puede copiar, porque habría dos dueños: se **mueve** con `std::move`. No cuesta más que un
puntero normal. Es la opción por defecto.

## `shared_ptr`: varios dueños

```cpp
#include <iostream>
#include <memory>

int main() {
    auto a = std::make_shared<int>(5);
    {
        auto b = a;
        std::cout << a.use_count() << "\n";
    }
    std::cout << a.use_count() << "\n";
}
```

```text
2
1
```

Lleva la cuenta de los dueños y libera cuando se va el último. Úsalo solo si de verdad no hay un
dueño claro.

## `weak_ptr`: mirar sin poseer

Si dos objetos se apuntan con `shared_ptr`, la cuenta nunca llega a cero y la memoria se pierde.
Uno de los dos debe ser `weak_ptr`:

```cpp
#include <iostream>
#include <memory>

struct Nodo {
    std::shared_ptr<Nodo> hijo;
    std::weak_ptr<Nodo> padre;  // con shared_ptr habría un ciclo
    ~Nodo() { std::cout << "nodo liberado\n"; }
};

int main() {
    auto padre = std::make_shared<Nodo>();
    padre->hijo = std::make_shared<Nodo>();
    padre->hijo->padre = padre;

    if (auto p = padre->hijo->padre.lock()) {
        std::cout << "el padre sigue vivo\n";
    }
}
```

```text
el padre sigue vivo
nodo liberado
nodo liberado
```

`lock()` devuelve un `shared_ptr`, vacío si el objeto ya no existe.

## Qué recibe una función

| La función… | Parámetro |
|---|---|
| solo usa el objeto | `const T&` o `T&` |
| lo usa, y puede no haberlo | `T*` |
| se queda con él | `std::unique_ptr<T>` |
| comparte la propiedad | `std::shared_ptr<T>` |

La mayoría solo lo usan: no les pases un puntero inteligente.

Antes de recurrir al montón, piensa si te vale una variable local o un `std::vector<T>`.

Sigue con [Semántica de movimiento](movimiento.md).
