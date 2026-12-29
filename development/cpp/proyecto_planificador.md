# Proyecto: planificador de tareas

Ejecutar tareas que dependen de otras, en un orden válido y aprovechando varios hilos. Es lo que
hacen `make`, los instaladores de paquetes o la integración continua.

## 1. El problema

`compilar` necesita `descargar`; `probar` y `documentar` necesitan `compilar`; `publicar` necesita
las dos. Es un **grafo**: hay que recorrerlo sin ejecutar nada antes de tiempo y detectar los
ciclos, que no tienen solución.

## 2. Ordenar por niveles

Se cuentan las dependencias pendientes de cada tarea. Las que tienen cero están listas; al
terminar, restan una a las que esperaban por ellas:

```cpp
#include <iostream>
#include <map>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>

using Dependencias = std::map<std::string, std::set<std::string>>;
using Niveles = std::vector<std::vector<std::string>>;

Niveles planificar(Dependencias pendientes) {
    Niveles niveles;
    while (!pendientes.empty()) {
        std::vector<std::string> listas;
        for (const auto& [tarea, necesita] : pendientes) {
            if (necesita.empty()) listas.push_back(tarea);
        }
        if (listas.empty()) throw std::runtime_error("hay un ciclo");

        for (const auto& tarea : listas) pendientes.erase(tarea);
        for (auto& [_, necesita] : pendientes) {
            for (const auto& tarea : listas) necesita.erase(tarea);
        }
        niveles.push_back(std::move(listas));
    }
    return niveles;
}

int main() {
    Dependencias tareas{
        {"descargar", {}},
        {"compilar", {"descargar"}},
        {"probar", {"compilar"}},
        {"documentar", {"compilar"}},
        {"publicar", {"probar", "documentar"}},
    };
    for (const auto& nivel : planificar(tareas)) {
        for (const auto& tarea : nivel) std::cout << tarea << " ";
        std::cout << "\n";
    }

    try {
        planificar({{"a", {"b"}}, {"b", {"a"}}});
    } catch (const std::exception& e) {
        std::cout << "error: " << e.what() << "\n";
    }
}
```

```text
descargar 
compilar 
documentar probar 
publicar 
error: hay un ciclo
```

`planificar` recibe el mapa por valor a propósito: lo va vaciando y no debe estropear el original.

## 3. Ejecutar cada nivel en paralelo

Las tareas de un mismo nivel no dependen entre sí:

```cpp
#include <functional>
#include <future>
#include <iostream>
#include <map>
#include <string>
#include <vector>

int main() {
    std::vector<std::vector<std::string>> niveles{{"descargar"}, {"compilar"}, {"documentar", "probar"}};
    std::map<std::string, std::function<int()>> trabajo{
        {"descargar", [] { return 3; }},
        {"compilar", [] { return 5; }},
        {"documentar", [] { return 1; }},
        {"probar", [] { return 2; }},
    };

    int total = 0;
    for (const auto& nivel : niveles) {
        std::vector<std::future<int>> enMarcha;
        for (const auto& tarea : nivel) {
            enMarcha.push_back(std::async(std::launch::async, trabajo.at(tarea)));
        }
        for (auto& resultado : enMarcha) total += resultado.get();
    }
    std::cout << total << "\n";
}
```

```text
11
```

`get()` espera a todas antes de pasar al nivel siguiente y relanza la excepción si alguna falla.
Los hilos no comparten datos: cada uno devuelve su resultado y los suma el principal. No hace
falta ningún `mutex`.

## 4. Para ampliarlo

1. Avisa si una tarea depende de otra que no existe. ¿Qué ocurre ahora?
2. En el error del ciclo, muestra las tareas implicadas.
3. Limita el número de hilos a `std::thread::hardware_concurrency()`.
4. No esperes al nivel completo: lanza cada tarea en cuanto terminen las suyas. Necesitarás una
   cola con `mutex` y `condition_variable`.
5. Lee las tareas de un archivo con el formato `publicar: probar documentar`.
