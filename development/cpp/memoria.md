# Pila, montón y tiempo de vida

Entender dónde vive cada dato es lo que distingue a C++.

| | Pila (*stack*) | Montón (*heap*) |
|---|---|---|
| Qué guarda | variables locales | lo que se pide en ejecución |
| Tamaño | pequeño: unos pocos MB | casi toda la memoria |
| Se libera | al cerrar el bloque | cuando alguien lo libera |
| Velocidad | inmediata | más lenta |

```cpp
#include <iostream>
#include <string>
#include <vector>

int main() {
    int edad = 30;                       // en la pila
    std::vector<int> datos(1'000'000);   // el objeto en la pila; sus datos, en el montón
    std::cout << sizeof(edad) << " " << sizeof(datos) << " " << datos.size() * sizeof(int) << "\n";
}
```

```text
4 24 4000000
```

`datos` ocupa 24 bytes en la pila: la dirección del bloque, su tamaño y su capacidad. Los 4 MB
están en el montón, y el propio `vector` los libera.

## Cuándo se destruye cada cosa

Un objeto local se destruye al salir de su bloque, en orden inverso al de creación:

```cpp
#include <iostream>
#include <string>

struct Aviso {
    std::string nombre;
    ~Aviso() { std::cout << "adiós " << nombre << "\n"; }
};

int main() {
    Aviso a{"a"};
    {
        Aviso b{"b"};
        std::cout << "dentro\n";
    }
    Aviso c{"c"};
    std::cout << "fin\n";
}
```

```text
dentro
adiós b
fin
adiós c
adiós a
```

`~Aviso` es el **destructor**: se ejecuta solo. Este orden garantizado es la base de casi todo lo
bueno de C++, como se verá en [RAII](raii.md).

## Cuatro duraciones

| Duración | Ejemplo | Vive |
|---|---|---|
| automática | variable local | hasta cerrar el bloque |
| dinámica | `new`, `make_unique` | hasta que se libera |
| estática | `static int veces;` o global | todo el programa |
| de hilo | `thread_local` | lo que el hilo |

```cpp
#include <iostream>

int siguiente() {
    static int contador = 0;  // se crea una vez y se conserva entre llamadas
    return ++contador;
}

int main() {
    siguiente();
    siguiente();
    std::cout << siguiente() << "\n";
}
```

```text
3
```

## La regla

Usa variables locales y contenedores. Recurre al montón de forma directa solo si un objeto debe
vivir más que el bloque que lo crea, o si su tipo se decide en ejecución.

Sigue con [Punteros](punteros.md).
