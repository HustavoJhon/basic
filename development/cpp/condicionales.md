# Condicionales

```cpp
#include <iostream>

int main() {
    int nota = 0;
    std::cin >> nota;

    if (nota >= 90) {
        std::cout << "excelente\n";
    } else if (nota >= 60) {
        std::cout << "aprobado\n";
    } else {
        std::cout << "suspenso\n";
    }
}
```

Con `72`:

```text
aprobado
```

Se ejecuta la primera rama verdadera. Usa llaves siempre, aunque haya una sola línea.

## El error clásico

`=` asigna y `==` compara. Esto compila y siempre entra, porque el resultado de asignar 5 es 5,
que cuenta como verdadero:

```cpp
int x = 0;
if (x = 5) { /* siempre */ }
```

`-Wall` lo avisa.

## Operador condicional

Para elegir entre dos valores:

```cpp
int edad = 20;
std::string tipo = edad >= 18 ? "adulto" : "menor";
```

## Una variable solo para el `if`

```cpp
#include <iostream>
#include <string>

int main() {
    std::string correo = "ana@ejemplo.com";
    if (auto lugar = correo.find('@'); lugar != std::string::npos) {
        std::cout << correo.substr(0, lugar) << "\n";
    }
}
```

```text
ana
```

`lugar` solo existe dentro del `if` y de su `else`.

## `switch`

Compara un entero, un carácter o un `enum` con valores fijos. No admite textos.

```cpp
#include <iostream>

int main() {
    char operacion = '+';
    std::cin >> operacion;
    switch (operacion) {
        case '+':
        case '-':
            std::cout << "suma o resta\n";
            break;
        case '*':
            std::cout << "producto\n";
            break;
        default:
            std::cout << "desconocida\n";
    }
}
```

Con `*`:

```text
producto
```

Sin `break`, la ejecución continúa en el caso siguiente. Si lo haces a propósito, escribe
`[[fallthrough]];` para que se note.

Sigue con [Bucles](bucles.md).
