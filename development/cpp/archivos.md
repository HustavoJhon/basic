# Archivos

```cpp
#include <fstream>
#include <iostream>
#include <string>

int main() {
    {
        std::ofstream salida("notas.txt");
        salida << "Ana 9\nLeo 7\n";
    }  // aquí se cierra solo

    std::ifstream entrada("notas.txt");
    if (!entrada) {
        std::cerr << "no se puede abrir notas.txt\n";
        return 1;
    }
    std::string nombre;
    int nota = 0;
    while (entrada >> nombre >> nota) {
        std::cout << nombre << " → " << nota << "\n";
    }
}
```

```text
Ana → 9
Leo → 7
```

Comprueba siempre que se ha abierto: si no existe, las lecturas fallan sin decir nada.

| Apertura | Efecto |
|---|---|
| `std::ofstream f("a.txt")` | crea el archivo o **borra su contenido** |
| `std::ofstream f("a.txt", std::ios::app)` | añade al final |
| `std::ifstream f("a.txt")` | lee |
| `std::ios::binary` | sin traducir saltos de línea |

## Línea a línea

```cpp
#include <iostream>
#include <map>
#include <sstream>
#include <string>

int main() {
    std::istringstream csv("nombre,precio\nRatón,20\nSilla,120\n");  // igual que un ifstream
    std::string linea;
    std::getline(csv, linea);  // cabecera

    std::map<std::string, double> precios;
    while (std::getline(csv, linea)) {
        std::istringstream campos(linea);
        std::string nombre;
        std::string precio;
        std::getline(campos, nombre, ',');
        std::getline(campos, precio, ',');
        precios[nombre] = std::stod(precio);
    }
    std::cout << precios["Ratón"] + precios["Silla"] << "\n";
}
```

```text
140
```

Si tus funciones reciben `std::istream&`, sirven para un archivo, para `std::cin` y para un texto
en las pruebas.

Esto vale para CSV sencillos. Si hay comillas o comas dentro de los campos, usa una biblioteca.

## Rutas y carpetas

```cpp
#include <filesystem>
#include <fstream>
#include <iostream>

namespace fs = std::filesystem;

int main() {
    fs::create_directories("datos/2026");
    std::ofstream(fs::path("datos") / "2026" / "enero.csv") << "a,b\n";

    for (const auto& elemento : fs::recursive_directory_iterator("datos")) {
        if (elemento.is_regular_file()) {
            std::cout << elemento.path().filename().string() << " " << elemento.file_size() << "\n";
        }
    }
    std::cout << fs::exists("otro.txt") << "\n";
}
```

```text
enero.csv 4
0
```

`/` une rutas con el separador de cada sistema. `fs::path` también da `extension()`, `stem()` y
`parent_path()`.

Las operaciones de `filesystem` lanzan `fs::filesystem_error` si fallan.

Sigue con [Varios archivos: cabeceras y espacios de nombres](varios_archivos.md).
