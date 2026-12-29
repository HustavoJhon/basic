# Hilos y tareas

Un programa puede hacer varias cosas a la vez con hilos. Compila con `-pthread`.

```cpp
#include <iostream>
#include <thread>
#include <vector>

int main() {
    std::vector<int> cuadrados(4);
    {
        std::vector<std::jthread> hilos;
        for (int i = 0; i < 4; ++i) {
            hilos.emplace_back([i, &cuadrados] { cuadrados[i] = i * i; });
        }
    }  // aquí se espera a todos

    for (int x : cuadrados) std::cout << x << " ";
    std::cout << "\n";
}
```

```text
0 1 4 9
```

`std::jthread` (C++20) espera a que termine el hilo al destruirse. Con el antiguo `std::thread`,
olvidar `join()` cierra el programa.

Cada hilo escribe en su propia posición: no comparten nada y no hace falta protegerlo. Captura `i`
por copia: por referencia, todos verían la misma variable, que además cambia.

## `std::async`: una tarea con resultado

```cpp
#include <future>
#include <iostream>
#include <numeric>
#include <vector>

long long sumar(const std::vector<int>& v, std::size_t desde, std::size_t hasta) {
    return std::accumulate(v.begin() + desde, v.begin() + hasta, 0LL);
}

int main() {
    std::vector<int> datos(1'000'000, 2);
    std::size_t mitad = datos.size() / 2;

    auto primera = std::async(std::launch::async, sumar, std::cref(datos), 0, mitad);
    long long segunda = sumar(datos, mitad, datos.size());

    std::cout << primera.get() + segunda << "\n";
}
```

```text
2000000
```

`get()` espera el resultado. Si la tarea lanzó una excepción, la relanza aquí. `std::cref` evita
copiar el vector.

## Cancelar

```cpp
#include <atomic>
#include <chrono>
#include <iostream>
#include <thread>

int main() {
    std::atomic<int> vueltas = 0;
    {
        std::jthread hilo([&](std::stop_token parar) {
            while (!parar.stop_requested()) {
                ++vueltas;
                std::this_thread::sleep_for(std::chrono::milliseconds(1));
            }
        });
        std::this_thread::sleep_for(std::chrono::milliseconds(20));
    }  // pide que pare y espera
    std::cout << (vueltas > 0) << "\n";
}
```

```text
1
```

Un hilo no se puede matar desde fuera: se le pide que pare y él lo comprueba.

## ¿Cuántos hilos?

Para cálculos, tantos como núcleos: `std::thread::hardware_concurrency()`. Crear más no acelera
nada. Dividir un trabajo muy pequeño lo hace más lento, porque crear un hilo también cuesta. Mide
antes y después.

Sigue con [Compartir datos entre hilos](sincronizacion.md).
