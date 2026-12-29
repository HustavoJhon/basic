# Compartir datos entre hilos

Si dos hilos usan el mismo dato y al menos uno lo modifica, hay una **condición de carrera**. Es
comportamiento indefinido, no solo un resultado incorrecto.

`contador++` parece un paso, pero son tres: leer, sumar y guardar. Entre medias puede entrar otro
hilo y perderse una suma.

## `mutex`: de uno en uno

```cpp
#include <iostream>
#include <mutex>
#include <thread>
#include <vector>

class Contador {
public:
    void sumar() {
        std::lock_guard cerrojo(mutex_);
        ++valor_;
    }
    int valor() const {
        std::lock_guard cerrojo(mutex_);
        return valor_;
    }

private:
    mutable std::mutex mutex_;
    int valor_ = 0;
};

int main() {
    Contador contador;
    {
        std::vector<std::jthread> hilos;
        for (int i = 0; i < 4; ++i) {
            hilos.emplace_back([&] {
                for (int j = 0; j < 1000; ++j) contador.sumar();
            });
        }
    }
    std::cout << contador.valor() << "\n";
}
```

```text
4000
```

`std::lock_guard` bloquea al crearse y desbloquea al destruirse, aunque haya una excepción. No
llames tú a `lock()` y `unlock()`.

Guarda el `mutex` junto a los datos que protege, y ambos privados.

## `atomic`: para un solo valor

```cpp
#include <atomic>
#include <iostream>
#include <thread>
#include <vector>

int main() {
    std::atomic<int> total = 0;
    {
        std::vector<std::jthread> hilos;
        for (int i = 0; i < 4; ++i) {
            hilos.emplace_back([&] { for (int j = 0; j < 1000; ++j) ++total; });
        }
    }
    std::cout << total << "\n";
}
```

```text
4000
```

Más rápido que un `mutex` para contadores e indicadores. No sirve para mantener varios valores de
acuerdo entre sí.

## Interbloqueo

Un hilo tiene A y espera B; otro tiene B y espera A. Ninguno avanza. Para evitarlo, bloquea los
dos a la vez:

```cpp
std::mutex a;
std::mutex b;
std::scoped_lock cerrojo(a, b);  // en un orden seguro
```

## Esperar un aviso

Una cola entre un hilo que produce y otro que consume:

```cpp
#include <condition_variable>
#include <iostream>
#include <mutex>
#include <queue>
#include <thread>

int main() {
    std::mutex mutex;
    std::condition_variable aviso;
    std::queue<int> cola;
    int suma = 0;
    {
        std::jthread consumidor([&] {
            for (int recibidos = 0; recibidos < 3; ++recibidos) {
                std::unique_lock cerrojo(mutex);
                aviso.wait(cerrojo, [&] { return !cola.empty(); });
                suma += cola.front();
                cola.pop();
            }
        });
        for (int x : {10, 20, 30}) {
            { std::lock_guard cerrojo(mutex); cola.push(x); }
            aviso.notify_one();
        }
    }
    std::cout << suma << "\n";
}
```

```text
60
```

`wait` suelta el cerrojo mientras duerme. La condición es imprescindible: a veces despierta sin
motivo.

## Consejos

- Lo más seguro es no compartir: da a cada hilo sus datos y une los resultados al final.
- Mantén el cerrojo el menor tiempo posible, y nunca mientras lees de la red o del disco.
- Compila con `-fsanitize=thread` para encontrar condiciones de carrera.

Sigue con [Rendimiento](rendimiento.md).
