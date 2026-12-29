# RAII: recursos sin fugas

RAII son las siglas en inglés de «adquirir un recurso es inicializar un objeto». La idea:

- el **constructor** consigue el recurso: memoria, un archivo, un bloqueo, una conexión;
- el **destructor** lo devuelve.

Como el destructor se ejecuta siempre al salir del bloque, el recurso no se puede olvidar.

```cpp
#include <iostream>
#include <stdexcept>
#include <string>

class Conexion {
public:
    explicit Conexion(std::string nombre) : nombre_{nombre} { std::cout << "abre " << nombre_ << "\n"; }
    ~Conexion() { std::cout << "cierra " << nombre_ << "\n"; }

    Conexion(const Conexion&) = delete;
    Conexion& operator=(const Conexion&) = delete;

private:
    std::string nombre_;
};

void trabajar(bool falla) {
    Conexion c{falla ? "B" : "A"};
    if (falla) throw std::runtime_error("algo va mal");
    std::cout << "todo bien\n";
}

int main() {
    trabajar(false);
    try {
        trabajar(true);
    } catch (const std::exception& e) {
        std::cout << "error: " << e.what() << "\n";
    }
}
```

```text
abre A
todo bien
cierra A
abre B
cierra B
error: algo va mal
```

`B` se cierra aunque la función termine con una excepción. No hace falta `finally`, ni recordar un
`close()` en cada `return`.

## Ya lo has usado

| Tipo | Recurso que gestiona |
|---|---|
| `std::vector`, `std::string` | memoria |
| `std::unique_ptr` | un objeto del montón |
| `std::ifstream`, `std::ofstream` | un archivo abierto |
| `std::lock_guard` | un `mutex` bloqueado |
| `std::jthread` | un hilo |

## El orden también ayuda

Los objetos se destruyen al revés de como se crearon. Si `consulta` usa `conexion` y se declara
después, se destruirá antes: nunca usará una conexión cerrada.

## Aplícalo a lo tuyo

Cuando veas dos operaciones que van siempre en pareja (abrir y cerrar, empezar y terminar,
bloquear y desbloquear), conviértelas en el constructor y el destructor de una clase pequeña. Un
ejemplo útil, un cronómetro:

```cpp
#include <chrono>
#include <iostream>

class Cronometro {
public:
    ~Cronometro() {
        auto tiempo = std::chrono::steady_clock::now() - inicio_;
        std::cerr << std::chrono::duration<double>(tiempo).count() << " s\n";
    }

private:
    std::chrono::steady_clock::time_point inicio_ = std::chrono::steady_clock::now();
};
```

Basta declarar `Cronometro c;` al principio de un bloque para medirlo.

Un destructor no debe lanzar excepciones: si ya se está gestionando otra, el programa termina.

Sigue con [Punteros inteligentes](punteros_inteligentes.md).
