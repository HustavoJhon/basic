# Errores y excepciones

Una excepción interrumpe la función y sube hasta que alguien la captura:

```cpp
#include <iostream>
#include <stdexcept>

double dividir(double a, double b) {
    if (b == 0) throw std::invalid_argument("el divisor es cero");
    return a / b;
}

int main() {
    try {
        std::cout << dividir(10, 4) << "\n";
        std::cout << dividir(1, 0) << "\n";
        std::cout << "esto no se ejecuta\n";
    } catch (const std::invalid_argument& e) {
        std::cout << "Error: " << e.what() << "\n";
    }
}
```

```text
2.5
Error: el divisor es cero
```

Al subir, los objetos locales de cada función se destruyen: por eso [RAII](raii.md) evita fugas.

## Captura por referencia constante

`catch (const std::exception& e)` captura cualquier error estándar. Coloca antes los más
concretos, porque se usa el primero que encaje.

| Excepción | Cuándo |
|---|---|
| `std::invalid_argument` | un argumento no vale |
| `std::out_of_range` | posición o clave inexistente |
| `std::runtime_error` | un fallo que no se podía prever |
| `std::bad_alloc` | no queda memoria |

## Tu propia excepción

```cpp
#include <iostream>
#include <stdexcept>
#include <string>

class SaldoInsuficiente : public std::runtime_error {
public:
    explicit SaldoInsuficiente(double falta)
        : std::runtime_error("faltan " + std::to_string(static_cast<int>(falta)) + " €"), falta_{falta} {}
    double falta() const { return falta_; }

private:
    double falta_;
};

int main() {
    try {
        throw SaldoInsuficiente{25};
    } catch (const SaldoInsuficiente& e) {
        std::cout << e.what() << " (" << e.falta() << ")\n";
    }
}
```

```text
faltan 25 € (25)
```

## ¿Excepción o valor?

| Situación | Usa |
|---|---|
| que falte es normal: buscar en una lista | `std::optional` |
| un fallo que quien llama no espera | excepción |
| un constructor no puede crear el objeto | excepción |
| un error de programación | `assert` |

C++23 añade `std::expected<T, E>`: el resultado, o el motivo del error.

## `noexcept`

Promete que la función no lanza. Si lo hace, el programa termina. Ponlo en destructores (ya lo
son), en operaciones de movimiento y en `swap`.

## Garantías

Una función es segura ante excepciones si, al fallar, no deja fugas ni objetos a medias. La forma
más sencilla: haz primero todo lo que pueda fallar, y cambia el estado al final.

No captures un error si no sabes qué hacer con él. Déjalo subir hasta donde se pueda informar al
usuario.

Sigue con [Archivos](archivos.md).
