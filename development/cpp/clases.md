# Clases

Una clase une datos con las operaciones que los mantienen válidos:

```cpp
#include <iostream>
#include <stdexcept>

class Cuenta {
public:
    explicit Cuenta(double inicial) : saldo_{inicial} {}

    void retirar(double cantidad) {
        if (cantidad > saldo_) throw std::runtime_error("saldo insuficiente");
        saldo_ -= cantidad;
    }

    double saldo() const { return saldo_; }

private:
    double saldo_;
};

int main() {
    Cuenta cuenta{100};
    cuenta.retirar(30);
    std::cout << cuenta.saldo() << "\n";
}
```

```text
70
```

| Parte | Significado |
|---|---|
| `public` | lo que puede usar cualquiera |
| `private` | solo accesible desde la propia clase |
| `Cuenta(double inicial)` | el **constructor**: crea el objeto |
| `: saldo_{inicial}` | lista de inicialización: da valor a los campos |
| `explicit` | impide convertir un número en `Cuenta` sin querer |
| `const` al final | el método no modifica el objeto |

Como `saldo_` es privado, nadie puede dejarlo negativo desde fuera. Esa regla que siempre se
cumple se llama **invariante**, y protegerla es la razón de ser de una clase. Si no hay ninguna,
basta un `struct`.

## Métodos `const`

Un objeto `const` solo admite métodos `const`. Marca así todos los que no modifican: si no, no se
podrán usar con `const Cuenta&`, que es como se pasan los objetos.

```cpp
class Contador {
public:
    int valor() { return valor_; }  // falta const

private:
    int valor_ = 0;
};

int leer(const Contador& c) { return c.valor(); }
```

```text
error: passing 'const Contador' as 'this' argument discards qualifiers
```

## Separar declaración y definición

En proyectos grandes, la clase se declara en un `.h` y sus métodos se definen en un `.cpp`:

```cpp
class Rectangulo {
public:
    Rectangulo(double ancho, double alto);
    double area() const;

private:
    double ancho_;
    double alto_;
};

Rectangulo::Rectangulo(double ancho, double alto) : ancho_{ancho}, alto_{alto} {}

double Rectangulo::area() const { return ancho_ * alto_; }
```

## Miembros `static`

Pertenecen a la clase y no a cada objeto: `static int total;` es un único contador compartido.

Sigue con [Construir y destruir objetos](constructores.md).
