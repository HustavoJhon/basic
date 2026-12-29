# Herencia y polimorfismo

El polimorfismo permite tratar igual a objetos de tipos distintos:

```cpp
#include <iostream>
#include <memory>
#include <vector>

class Figura {
public:
    virtual ~Figura() = default;
    virtual double area() const = 0;  // pura: cada hija debe definirla
};

class Cuadrado : public Figura {
public:
    explicit Cuadrado(double lado) : lado_{lado} {}
    double area() const override { return lado_ * lado_; }

private:
    double lado_;
};

class Circulo : public Figura {
public:
    explicit Circulo(double radio) : radio_{radio} {}
    double area() const override { return 3.14159 * radio_ * radio_; }

private:
    double radio_;
};

int main() {
    std::vector<std::unique_ptr<Figura>> figuras;
    figuras.push_back(std::make_unique<Cuadrado>(2));
    figuras.push_back(std::make_unique<Circulo>(1));
    for (const auto& figura : figuras) {
        std::cout << figura->area() << "\n";
    }
}
```

```text
4
3.14159
```

| Palabra | Significa |
|---|---|
| `virtual` | se decide en ejecución qué versión se llama |
| `= 0` | método puro: la clase es **abstracta** y no se puede crear |
| `override` | el compilador comprueba que redefine uno de la base |
| `final` | nadie más puede redefinirlo o heredar |

## Tres reglas

1. **Destructor virtual** en toda clase base. Sin él, borrar un `Cuadrado` a través de `Figura*`
   es comportamiento
   indefinido.
2. Escribe siempre `override`. Una errata en la firma crearía otro método distinto sin avisar.
3. Usa punteros o referencias. Copiar una hija en una variable de la base **recorta** lo que tiene
   de más:

```cpp
#include <iostream>

struct Animal {
    virtual ~Animal() = default;
    virtual const char* sonido() const { return "..."; }
};

struct Perro : Animal {
    const char* sonido() const override { return "guau"; }
};

int main() {
    Perro perro;
    Animal copia = perro;          // recortado: ya no es un perro
    const Animal& referencia = perro;
    std::cout << copia.sonido() << " " << referencia.sonido() << "\n";
}
```

```text
... guau
```

## Reutilizar no es heredar

Hereda solo si se cumple «es un» en todos los casos: un `Circulo` es una `Figura`. Para aprovechar
código, mejor un campo:
un `Coche` **tiene** un `Motor`. Es la **composición**, y casi siempre es más flexible.

## Alternativas

- Un conjunto cerrado de tipos: [`std::variant`](vocabulario.md).
- Tipos conocidos al compilar: [plantillas](plantillas.md).

La herencia compensa cuando otros deben poder añadir tipos nuevos sin tocar tu código.

Sigue con [Contenedores: elegir bien](contenedores.md).
