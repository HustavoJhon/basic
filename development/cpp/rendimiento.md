# Rendimiento

## Medir primero

```bash
g++ -std=c++20 -O2 -g -o app app.cpp
perf record ./app && perf report     # qué funciones consumen el tiempo (Linux)
```

Sin `-O2` las medidas no significan nada: el código sin optimizar puede ser diez veces más lento.

```cpp
#include <chrono>
#include <iostream>
#include <numeric>
#include <vector>

int main() {
    std::vector<int> datos(5'000'000, 1);
    auto inicio = std::chrono::steady_clock::now();
    long long suma = std::accumulate(datos.begin(), datos.end(), 0LL);
    auto fin = std::chrono::steady_clock::now();

    std::cout << suma << "\n";
    std::cerr << std::chrono::duration<double, std::milli>(fin - inicio).count() << " ms\n";
}
```

```text
5000000
```

Usa `steady_clock`: el reloj del sistema puede cambiar de hora. Repite la medida varias veces, y
usa el resultado para que el compilador no elimine el cálculo.

## Lo que más importa, en orden

1. **El algoritmo.** Buscar en un `vector` dentro de un bucle recorre n × n elementos; con un
   `unordered_set`, n.
2. **La memoria.** Los datos contiguos son mucho más rápidos que los dispersos: `vector` gana a
   `list` casi siempre.
3. **Las copias y reservas** innecesarias.
4. Los detalles, solo si las medidas los señalan.

## La memoria caché

Leer de la RAM es unas cien veces más lento que de la caché. El procesador trae los datos por
bloques, así que conviene recorrerlos en orden:

```cpp
#include <iostream>
#include <vector>

int main() {
    const int n = 1000;
    std::vector<int> tabla(n * n, 1);
    long long suma = 0;
    for (int fila = 0; fila < n; ++fila) {
        for (int columna = 0; columna < n; ++columna) {
            suma += tabla[fila * n + columna];  // posiciones seguidas
        }
    }
    std::cout << suma << "\n";
}
```

```text
1000000
```

Intercambiar los dos bucles da el mismo resultado, pero salta mil posiciones en cada paso y puede
tardar varias veces más.

## Copias que se cuelan

| Código | Problema | Mejor |
|---|---|---|
| `for (auto x : textos)` | copia cada texto | `const auto& x` |
| `void f(std::vector<int> v)` | copia el vector | `const std::vector<int>& v` |
| `push_back` en un bucle largo | varias reservas | `reserve` antes |
| `a = a + b` con textos | crea un temporal | `a += b` |

## Lo que ya hace el compilador

Con `-O2` integra funciones pequeñas, elimina cálculos repetidos y evita copias al devolver. No
escribas código rebuscado para eso: a menudo le estorba. Escribe claro, mide y cambia solo lo que
se note.

Sigue con [Proyecto: inventario](proyecto_inventario.md).
