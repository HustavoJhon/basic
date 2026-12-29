# Errores de memoria

C++ no comprueba los accesos a memoria. Un error puede fallar hoy, mañana o solo en el equipo del
cliente.

| Error | Ejemplo |
|---|---|
| Fuera de límites | `datos[datos.size()]` |
| Uso tras liberar | usar un puntero después de `delete` |
| Doble liberación | dos `delete` del mismo puntero |
| Fuga | olvidar el `delete` |
| Referencia colgante | devolver `&` a una variable local |
| Sin inicializar | leer un `int x;` sin valor |

## Comportamiento indefinido

El estándar no dice qué ocurre en esos casos, y el compilador **da por hecho que nunca pasan**.
Por eso puede eliminar código que a ti te parece razonable. «En mi equipo funciona» no demuestra
nada.

## Iteradores y referencias invalidados

El más traicionero, porque no hay ni un puntero a la vista:

```cpp
#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{1, 2, 3};
    int& primero = datos[0];
    datos.push_back(4);           // puede trasladar todo el bloque
    std::cout << primero << "\n"; // apunta a memoria ya liberada
}
```

```text
ERROR: AddressSanitizer: heap-use-after-free
```

Solución: guarda la posición en lugar de la referencia, o pide la referencia después de añadir.

## Borrar mientras se recorre

```cpp
#include <iostream>
#include <vector>

int main() {
    std::vector<int> datos{1, 2, 3, 4, 5, 6};
    std::erase_if(datos, [](int x) { return x % 2 == 0; });
    for (int x : datos) std::cout << x << " ";
    std::cout << "\n";
}
```

```text
1 3 5
```

`std::erase_if` (C++20) evita el bucle manual, donde es fácil saltarse elementos o usar un
iterador inválido.

## Cómo evitarlos

| En lugar de… | Usa |
|---|---|
| `new` y `delete` | `std::vector`, `std::string`, `std::make_unique` |
| `int datos[10]` | `std::array<int, 10>` |
| puntero y tamaño | `std::span` |
| `char*` | `std::string` o `std::string_view` |
| índices a mano | `for (auto& x : datos)` |

Y dos hábitos: compila con `-Wall -Wextra` y ejecuta tus pruebas con
`-fsanitize=address,undefined`.

## Por qué importa

La mayoría de los fallos graves de seguridad en programas de C y C++ son errores de memoria: un
atacante los aprovecha para leer datos ajenos o ejecutar su código.

Sigue con [Clases](clases.md).
