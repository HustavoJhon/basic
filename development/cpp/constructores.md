# Construir y destruir objetos

## Varios constructores

```cpp
#include <iostream>
#include <string>

class Usuario {
public:
    Usuario() = default;
    explicit Usuario(std::string nombre) : Usuario{nombre, 18} {}  // delega en otro
    Usuario(std::string nombre, int edad) : nombre_{nombre}, edad_{edad} {}

    void mostrar() const { std::cout << nombre_ << " " << edad_ << "\n"; }

private:
    std::string nombre_ = "anónimo";
    int edad_ = 0;
};

int main() {
    Usuario{}.mostrar();
    Usuario{"Ana"}.mostrar();
    Usuario{"Leo", 40}.mostrar();
}
```

```text
anónimo 0
Ana 18
Leo 40
```

`= default` pide al compilador la versión automática. Dar un valor a cada campo donde se declara
evita dejarlos sin inicializar.

## Usa la lista de inicialización

```cpp
#include <string>

class Libro {
public:
    explicit Libro(const std::string& titulo) : titulo_{titulo} {}  // lo crea ya con su valor

private:
    const std::string titulo_;
};
```

Asignar dentro de las llaves crearía el campo vacío y luego lo cambiaría. Con un campo `const` o
una referencia ni siquiera compila. Los campos se inicializan en el orden en que están
**declarados**, no en el de la lista.

## Copiar

Si no dices nada, un objeto se copia campo a campo. Suele ser lo correcto:

```cpp
#include <iostream>
#include <vector>

struct Lista {
    std::vector<int> datos;
};

int main() {
    Lista a{{1, 2, 3}};
    Lista b = a;       // copia independiente
    b.datos[0] = 99;
    std::cout << a.datos[0] << " " << b.datos[0] << "\n";
}
```

```text
1 99
```

Deja de ser correcto si un campo es un puntero que la clase debe liberar: las dos copias
apuntarían a lo mismo y lo liberarían dos veces.

## Prohibir la copia

Tiene sentido cuando el objeto representa algo único, como una conexión:

```cpp
class Conexion {
public:
    Conexion() = default;
    Conexion(const Conexion&) = delete;
    Conexion& operator=(const Conexion&) = delete;
};

int main() {
    Conexion a;
    Conexion b = a;  // no compila
}
```

```text
error: use of deleted function 'Conexion::Conexion(const Conexion&)'
```

## La regla de cero

La mejor clase no define destructor, ni copia, ni movimiento: sus campos (`std::string`,
`std::vector`, `std::unique_ptr`) ya saben gestionarse.

La **regla de cinco** es la otra cara: si necesitas escribir una de estas operaciones,
probablemente necesites las cinco: destructor, copia y asignación por copia, movimiento y
asignación por movimiento.

Sigue con [RAII: recursos sin fugas](raii.md).
