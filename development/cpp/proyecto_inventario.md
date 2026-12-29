# Proyecto: inventario

Un programa que guarda productos y responde a órdenes por la entrada. Reúne clases, contenedores,
errores y archivos.

## 1. Qué debe hacer

| Orden | Efecto |
|---|---|
| `alta nombre precio` | añade un producto |
| `entra nombre n` | suma unidades |
| `sale nombre n` | resta, si hay suficientes |
| `lista` | muestra los productos en orden y el valor total |

## 2. Separar responsabilidades

- `Inventario` conoce las reglas. No lee ni escribe en pantalla.
- `ejecutar` interpreta las órdenes.
- `main` solo conecta la entrada y la salida.

```cpp
#include <iostream>
#include <map>
#include <sstream>
#include <stdexcept>
#include <string>

struct Producto {
    double precio = 0;
    int unidades = 0;
};

class Inventario {
public:
    void alta(const std::string& nombre, double precio) {
        if (precio < 0) throw std::invalid_argument("precio negativo");
        if (!productos_.emplace(nombre, Producto{precio, 0}).second) {
            throw std::invalid_argument(nombre + " ya existe");
        }
    }

    void mover(const std::string& nombre, int cantidad) {
        auto it = productos_.find(nombre);
        if (it == productos_.end()) throw std::invalid_argument(nombre + " no existe");
        if (it->second.unidades + cantidad < 0) {
            throw std::runtime_error("solo quedan " + std::to_string(it->second.unidades));
        }
        it->second.unidades += cantidad;
    }

    double valor() const {
        double total = 0;
        for (const auto& [_, p] : productos_) total += p.precio * p.unidades;
        return total;
    }

    const std::map<std::string, Producto>& productos() const { return productos_; }

private:
    std::map<std::string, Producto> productos_;
};

void ejecutar(Inventario& inventario, const std::string& linea, std::ostream& salida) {
    std::istringstream partes(linea);
    std::string orden;
    std::string nombre;
    partes >> orden;
    if (orden == "lista") {
        for (const auto& [n, p] : inventario.productos()) salida << n << " " << p.unidades << "\n";
        salida << "total " << inventario.valor() << "\n";
        return;
    }
    double numero = 0;
    if (!(partes >> nombre >> numero)) throw std::invalid_argument("orden incompleta: " + linea);
    if (orden == "alta") inventario.alta(nombre, numero);
    else if (orden == "entra") inventario.mover(nombre, static_cast<int>(numero));
    else if (orden == "sale") inventario.mover(nombre, -static_cast<int>(numero));
    else throw std::invalid_argument("orden desconocida: " + orden);
}

int main() {
    Inventario inventario;
    std::string linea;
    while (std::getline(std::cin, linea)) {
        try {
            ejecutar(inventario, linea, std::cout);
        } catch (const std::exception& e) {
            std::cout << "error: " << e.what() << "\n";
        }
    }
}
```

Con esta entrada:

```text
alta silla 120
alta raton 20
entra raton 5
sale raton 9
sale mesa 1
entra silla 2
lista
```

```text
error: solo quedan 5
error: mesa no existe
raton 5
silla 2
total 340
```

Un error no detiene el programa ni deja el inventario a medias: `mover` comprueba todo antes de
cambiar nada.

## 3. Decisiones

- `std::map` mantiene los nombres ordenados para `lista`.
- `productos()` devuelve una referencia `const`: se puede leer, pero no saltarse las reglas.
- `ejecutar` recibe la salida como parámetro, así que se puede probar con un `std::ostringstream`.

## 4. Para ampliarlo

1. Divide el código en `inventario.h`, `inventario.cpp` y `main.cpp`, con CMake.
2. Guarda el inventario en un archivo al terminar y cárgalo al empezar.
3. Añade `deshacer`, con una pila de operaciones.
4. Escribe pruebas para los límites: retirar todo, retirar uno más, dar de alta dos veces.

Sigue con [Proyecto: planificador de tareas](proyecto_planificador.md).
