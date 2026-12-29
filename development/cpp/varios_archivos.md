# Varios archivos: cabeceras y espacios de nombres

Un proyecto se divide en **cabeceras** (`.h` o `.hpp`), con declaraciones, y **fuentes** (`.cpp`),
con el código.

`precio.h`:

```cpp
#pragma once

namespace tienda {

double con_iva(double precio);

}
```

`precio.cpp`:

```cpp
#include "precio.h"

namespace tienda {

double con_iva(double precio) { return precio * 1.21; }

}
```

`main.cpp`:

```cpp
#include <iostream>

#include "precio.h"

int main() {
    std::cout << tienda::con_iva(100) << "\n";
}
```

```bash
g++ -std=c++20 -Wall -Wextra -o tienda main.cpp precio.cpp
```

| Parte | Para qué |
|---|---|
| `#pragma once` | que la cabecera no se incluya dos veces |
| `#include "…"` | busca primero en tu proyecto |
| `#include <…>` | bibliotecas instaladas |
| `namespace` | evita choques de nombres |

## Qué ocurre al compilar

1. El **preprocesador** pega el contenido de cada `#include`.
2. El **compilador** traduce cada `.cpp` por separado a un archivo objeto, `.o`.
3. El **enlazador** une los objetos y las bibliotecas en el ejecutable.

Solo hace falta recompilar los `.cpp` que cambian. Por eso los proyectos grandes se dividen así, y
se ocupa de ello [CMake](cmake.md).

## Errores de enlazado

| Mensaje | Causa |
|---|---|
| `undefined reference to 'f()'` | está declarada, pero falta su definición o su `.cpp` |
| `multiple definition of 'f()'` | está definida en una cabecera incluida en varios `.cpp` |

Lo segundo se arregla dejando solo la declaración en la cabecera, o marcando la función como
`inline`. Las plantillas, las funciones `constexpr` y los métodos definidos dentro de la clase ya
lo son.

## Buenas costumbres

- Incluye en cada archivo lo que ese archivo usa.
- Nunca escribas `using namespace std;` en una cabecera: se lo impones a quien la incluya.
- Lo que solo usa un `.cpp`, dentro de un `namespace { … }` sin nombre.

## Módulos

C++20 trae los módulos, `import`, que evitan repetir trabajo al compilar. Los compiladores ya los
admiten, pero la mayoría de los proyectos sigue con cabeceras.

Sigue con [CMake y dependencias](cmake.md).
