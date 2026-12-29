# Funciones

Una función declara qué recibe y qué devuelve:

```cpp
#include <iostream>

double area(double ancho, double alto) {
    return ancho * alto;
}

void saludar(const std::string& nombre) {
    std::cout << "Hola, " << nombre << "\n";
}

int main() {
    saludar("Ana");
    std::cout << area(3, 2.5) << "\n";
}
```

```text
Hola, Ana
7.5
```

`void` significa que no devuelve nada.

## Declarar antes de usar

El compilador lee de arriba abajo. Si quieres dejar `main` arriba, declara antes la función:

```cpp
#include <iostream>

int doble(int x);  // declaración

int main() {
    std::cout << doble(21) << "\n";
}

int doble(int x) {  // definición
    return x * 2;
}
```

```text
42
```

Las declaraciones son lo que se guarda en los archivos de cabecera.

## Valores por defecto y sobrecarga

```cpp
#include <iostream>
#include <string>

std::string linea(int largo = 5, char c = '-') {
    return std::string(largo, c);
}

int mayor(int a, int b) { return a > b ? a : b; }
int mayor(int a, int b, int c) { return mayor(mayor(a, b), c); }

int main() {
    std::cout << linea() << linea(3, '=') << " " << mayor(4, 9, 2) << "\n";
}
```

```text
-----=== 9
```

Varias funciones pueden compartir nombre si cambian sus parámetros. El tipo devuelto no cuenta.

## Devolver varios valores

```cpp
#include <iostream>
#include <vector>

struct Resumen {
    int minimo;
    int maximo;
};

Resumen resumir(const std::vector<int>& datos) {
    Resumen r{datos[0], datos[0]};
    for (int x : datos) {
        if (x < r.minimo) r.minimo = x;
        if (x > r.maximo) r.maximo = x;
    }
    return r;
}

int main() {
    auto [minimo, maximo] = resumir({4, -2, 9});
    std::cout << minimo << " " << maximo << "\n";
}
```

```text
-2 9
```

Un `struct` con nombres claros es mejor que varios parámetros de salida.

## Recursividad

```cpp
long long factorial(int n) {
    return n <= 1 ? 1 : n * factorial(n - 1);
}
```

Toda recursión necesita un caso que termine. Si no, la pila se agota y el programa se cierra.

## Consejos

- Una función, una tarea. Si necesitas «y» para describirla, son dos.
- Marca con `[[nodiscard]]` las que no tiene sentido llamar sin usar su resultado.

Sigue con [Referencias y paso de parámetros](referencias.md).
