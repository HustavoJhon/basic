# CMake y dependencias

CMake describe el proyecto y genera lo necesario para compilarlo en cualquier sistema.

```text
tienda/
├── CMakeLists.txt
├── include/tienda/precio.h
├── src/precio.cpp
├── src/main.cpp
└── tests/precio_test.cpp
```

```cmake
cmake_minimum_required(VERSION 3.20)
project(tienda LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(nucleo src/precio.cpp)
target_include_directories(nucleo PUBLIC include)
target_compile_options(nucleo PRIVATE -Wall -Wextra)

add_executable(tienda src/main.cpp)
target_link_libraries(tienda PRIVATE nucleo)

enable_testing()
add_executable(precio_test tests/precio_test.cpp)
target_link_libraries(precio_test PRIVATE nucleo)
add_test(NAME precio COMMAND precio_test)
```

```bash
cmake -S . -B build -DCMAKE_BUILD_TYPE=Debug
cmake --build build --parallel
./build/tienda
ctest --test-dir build --output-on-failure
```

La carpeta `build` se puede borrar y volver a crear: no la subas a Git.

## Los conceptos

| Orden | Qué hace |
|---|---|
| `add_executable` | define un programa |
| `add_library` | código compartido entre varios |
| `target_link_libraries` | quién usa a quién |
| `PRIVATE` | solo para este objetivo |
| `PUBLIC` | también para quien lo use |

Poner el código en una biblioteca y dejar `main.cpp` casi vacío permite probarlo sin el programa.

| `CMAKE_BUILD_TYPE` | Para |
|---|---|
| `Debug` | desarrollar: con información para el depurador |
| `Release` | publicar: optimizado |
| `RelWithDebInfo` | medir el rendimiento |

## Bibliotecas de otros

Si está instalada en el sistema:

```cmake
find_package(SQLite3 REQUIRED)
target_link_libraries(tienda PRIVATE SQLite::SQLite3)
```

Si no, CMake puede descargarla:

```cmake
include(FetchContent)
FetchContent_Declare(json
    URL https://github.com/nlohmann/json/releases/download/v3.11.3/json.tar.xz)
FetchContent_MakeAvailable(json)
target_link_libraries(tienda PRIVATE nlohmann_json::nlohmann_json)
```

Fija siempre una versión concreta. En proyectos con muchas dependencias se usan gestores como
**vcpkg** o **Conan**.

## Analizadores desde CMake

```bash
cmake -S . -B build-asan -DCMAKE_CXX_FLAGS="-fsanitize=address,undefined"
```

Una segunda carpeta permite tener las dos versiones a la vez.

Sigue con [Pruebas](pruebas.md).
