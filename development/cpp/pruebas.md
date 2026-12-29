# Pruebas

Una prueba ejecuta tu código con una entrada conocida y comprueba el resultado. Puedes empezar sin
instalar nada:

```cpp
#include <iostream>
#include <string>

std::string clasificar(int nota) {
    if (nota >= 90) return "excelente";
    return nota >= 60 ? "aprobado" : "suspenso";
}

int fallos = 0;

template <typename T, typename U>
void comprobar(const std::string& nombre, const T& obtenido, const U& esperado) {
    if (obtenido == esperado) return;
    std::cout << "✗ " << nombre << ": " << obtenido << " en lugar de " << esperado << "\n";
    ++fallos;
}

int main() {
    comprobar("justo en 60", clasificar(60), "aprobado");
    comprobar("por debajo", clasificar(59), "suspenso");
    comprobar("justo en 90", clasificar(90), "excelente");
    std::cout << (fallos == 0 ? "todo bien" : "hay fallos") << "\n";
    return fallos == 0 ? 0 : 1;
}
```

```text
todo bien
```

`return 1` indica que algo falló: así lo sabe `ctest` o el servidor de integración continua.

## Con una biblioteca

**Catch2** y **GoogleTest** son las más usadas. Con Catch2:

```cpp
#include <catch2/catch_test_macros.hpp>

#include "notas.h"

TEST_CASE("clasificar respeta los límites") {
    REQUIRE(clasificar(60) == "aprobado");
    REQUIRE(clasificar(59) == "suspenso");

    SECTION("una nota negativa es un error") {
        REQUIRE_THROWS_AS(clasificar(-1), std::invalid_argument);
    }
}
```

`REQUIRE` muestra los dos valores cuando falla. Cada `SECTION` empieza desde el principio del
caso, sin arrastrar cambios.

## Qué probar

- Los **límites**: 0, 1, vacío, el máximo, justo antes y justo después.
- Los errores: que se lance la excepción correcta.
- Cada fallo corregido: la prueba que lo habría detectado.

## Código fácil de probar

```cpp
#include <iostream>
#include <sstream>

int sumar(std::istream& entrada) {
    int total = 0;
    for (int x; entrada >> x;) total += x;
    return total;
}

int main() {
    std::istringstream falso("1 2 3");
    std::cout << (sumar(falso) == 6) << "\n";
}
```

```text
1
```

Recibir `std::istream&` en lugar de usar `std::cin` permite probar sin teclado. Lo mismo sirve
para el reloj, la red o los números aleatorios: pásalos como parámetro.

Ejecuta las pruebas con `-fsanitize=address,undefined`: también encontrarán errores de memoria.

Sigue con [Hilos y tareas](hilos.md).
