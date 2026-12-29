# `optional`, `variant`, `string_view` y `span`

Tipos pequeños que dicen con claridad qué recibe o devuelve una función.

## `std::optional`: puede no haber valor

```cpp
#include <iostream>
#include <optional>
#include <string>

std::optional<int> a_numero(const std::string& texto) {
    if (texto.empty() || texto.find_first_not_of("0123456789") != std::string::npos) {
        return std::nullopt;
    }
    return std::stoi(texto);
}

int main() {
    for (const char* texto : {"42", "hola"}) {
        if (auto n = a_numero(texto)) {
            std::cout << *n + 1 << "\n";
        } else {
            std::cout << texto << " no es un número\n";
        }
    }
    std::cout << a_numero("x").value_or(-1) << "\n";
}
```

```text
43
hola no es un número
-1
```

Es mejor que devolver `-1` como señal: quien llama no puede confundirlo con un resultado. Usar
`*n` sin comprobar es comportamiento indefinido; `n.value()` lanza una excepción.

## `std::variant`: uno entre varios tipos

```cpp
#include <iostream>
#include <string>
#include <variant>

struct Efectivo {};
struct Tarjeta { std::string numero; };

using Pago = std::variant<Efectivo, Tarjeta>;

std::string describir(const Pago& pago) {
    if (const auto* tarjeta = std::get_if<Tarjeta>(&pago)) {
        return "tarjeta acabada en " + tarjeta->numero.substr(tarjeta->numero.size() - 4);
    }
    return "efectivo";
}

int main() {
    std::cout << describir(Efectivo{}) << ", " << describir(Tarjeta{"4111222233334444"}) << "\n";
}
```

```text
efectivo, tarjeta acabada en 4444
```

Para obligarte a tratar todos los casos, usa `std::visit`: si falta uno, no compila.

```cpp
#include <iostream>
#include <string>
#include <variant>

template <class... Casos>
struct segun : Casos... { using Casos::operator()...; };

int main() {
    std::variant<int, std::string> dato = "hola";
    std::visit(segun{
        [](int n) { std::cout << "número " << n << "\n"; },
        [](const std::string& s) { std::cout << "texto " << s << "\n"; },
    }, dato);
}
```

```text
texto hola
```

`segun` es una receta conocida que une varias lambdas en un solo objeto.

## `std::string_view` y `std::span`: mirar sin copiar

```cpp
#include <iostream>
#include <span>
#include <string>
#include <string_view>
#include <vector>

bool es_comentario(std::string_view linea) { return linea.starts_with('#'); }

int suma(std::span<const int> datos) {
    int total = 0;
    for (int x : datos) total += x;
    return total;
}

int main() {
    std::vector<int> v{1, 2, 3, 4};
    std::cout << es_comentario("# nota") << " " << suma(v) << " " << suma(std::span(v).first(2)) << "\n";
}
```

```text
1 10 3
```

Aceptan cualquier texto o secuencia contigua sin copiarla. Son ideales como **parámetros**. No los
guardes ni los devuelvas si el original puede desaparecer: solo apuntan a él.

Sigue con [Plantillas](plantillas.md).
