# Punteros

Un puntero guarda la **dirección** de otro objeto:

```cpp
#include <iostream>

int main() {
    int edad = 30;
    int* p = &edad;   // & obtiene la dirección
    *p += 1;          // * accede al valor
    std::cout << edad << " " << (p == &edad) << "\n";

    int otra = 5;
    p = &otra;        // un puntero puede cambiar de objeto
    std::cout << *p << "\n";
}
```

```text
31 1
5
```

| | Referencia | Puntero |
|---|---|---|
| Puede no apuntar a nada | no | sí, `nullptr` |
| Puede cambiar de objeto | no | sí |
| Acceso | `x` | `*p`, `p->campo` |

Usa una referencia siempre que puedas, y un puntero si «ninguno» es una respuesta posible.

## `nullptr`

```cpp
#include <iostream>
#include <string>
#include <vector>

struct Cliente {
    std::string nombre;
    int puntos;
};

const Cliente* buscar(const std::vector<Cliente>& clientes, const std::string& nombre) {
    for (const auto& cliente : clientes) {
        if (cliente.nombre == nombre) return &cliente;
    }
    return nullptr;
}

int main() {
    std::vector<Cliente> clientes{{"Ana", 10}, {"Leo", 4}};
    for (const char* nombre : {"Leo", "Eva"}) {
        if (const Cliente* c = buscar(clientes, nombre)) {
            std::cout << c->nombre << " " << c->puntos << "\n";
        } else {
            std::cout << nombre << " no está\n";
        }
    }
}
```

```text
Leo 4
Eva no está
```

Usar un puntero nulo cierra el programa. Compruébalo antes.

## `const` y punteros

Se lee de derecha a izquierda:

| Declaración | Significa |
|---|---|
| `const int* p` | no puedes cambiar el valor a través de `p` |
| `int* const p` | no puedes hacer que `p` apunte a otro sitio |
| `const int* const p` | ninguna de las dos |

## `new` y `delete`

```cpp
int* datos = new int[3]{1, 2, 3};
delete[] datos;
```

`new` pide memoria del montón y alguien tiene que devolverla: `delete` si es un objeto y
`delete[]` si es un array. En código moderno **casi nunca se escriben**: se usan `std::vector` o
[punteros inteligentes](punteros_inteligentes.md). Conócelos para entender código antiguo.

Un puntero normal, como el de `buscar`, solo mira: nunca es responsable de liberar.

Sigue con [Errores de memoria](errores_memoria.md).
