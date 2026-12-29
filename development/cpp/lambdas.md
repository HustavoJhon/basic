# Lambdas

Una lambda es una función sin nombre que se escribe donde se usa:

```cpp
#include <algorithm>
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::vector<std::string> nombres{"Leonardo", "Ana", "Elena"};
    std::sort(nombres.begin(), nombres.end(),
              [](const std::string& a, const std::string& b) { return a.size() < b.size(); });
    for (const auto& n : nombres) std::cout << n << " ";
    std::cout << "\n";
}
```

```text
Ana Elena Leonardo
```

Sus partes son `[captura](parámetros) { cuerpo }`.

## La captura

Decide qué variables de fuera puede usar:

```cpp
#include <iostream>

int main() {
    int limite = 10;
    int veces = 0;

    auto supera = [limite, &veces](int x) {
        ++veces;
        return x > limite;
    };

    limite = 1000;  // no afecta: la lambda guardó una copia
    std::cout << supera(50) << supera(5) << " " << veces << "\n";
}
```

```text
10 2
```

| Captura | Efecto |
|---|---|
| `[]` | nada |
| `[x]` | una copia de `x` |
| `[&x]` | una referencia a `x` |
| `[=]`, `[&]` | todo lo que use, por copia o por referencia |
| `[p = std::move(p)]` | mueve `p` a la lambda |
| `[this]` | el objeto actual |

Si la lambda va a sobrevivir a la función, no captures por referencia: las variables locales ya no
existirán.

## Parámetros `auto`

```cpp
#include <iostream>
#include <string>

int main() {
    auto doble = [](const auto& x) { return x + x; };
    std::cout << doble(4) << " " << doble(std::string("ja")) << "\n";
}
```

```text
8 jaja
```

## Guardarlas

```cpp
#include <functional>
#include <iostream>
#include <map>

int main() {
    std::map<char, std::function<double(double, double)>> operaciones{
        {'+', [](double a, double b) { return a + b; }},
        {'*', [](double a, double b) { return a * b; }},
    };
    std::cout << operaciones['*'](6, 7) << "\n";
}
```

```text
42
```

`std::function<Resultado(Parámetros)>` guarda cualquier función compatible, con un pequeño coste.
Si solo la necesitas como variable local, `auto` es mejor.

Sigue con [Algoritmos de la biblioteca estándar](algoritmos.md).
