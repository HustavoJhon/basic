# Referencias y paso de parámetros

Por defecto, una función recibe una **copia**. Con `&` recibe el original:

```cpp
#include <iostream>

void por_valor(int x) { x = 100; }
void por_referencia(int& x) { x = 100; }

int main() {
    int a = 1;
    int b = 1;
    por_valor(a);
    por_referencia(b);
    std::cout << a << " " << b << "\n";
}
```

```text
1 100
```

Una referencia es otro nombre para una variable que ya existe. Hay que darle valor al crearla y no
puede cambiar de objeto.

## Qué elegir

| Quieres… | Parámetro |
|---|---|
| leer algo pequeño (`int`, `double`, `char`) | `int x` |
| leer algo grande sin copiarlo | `const std::string& x` |
| modificar el original | `std::string& x` |
| quedarte con una copia propia | `std::string x` |

```cpp
#include <iostream>
#include <string>
#include <vector>

std::size_t letras(const std::vector<std::string>& palabras) {
    std::size_t total = 0;
    for (const auto& palabra : palabras) total += palabra.size();
    return total;
}

int main() {
    std::cout << letras({"uno", "cuatro"}) << "\n";
}
```

```text
9
```

Copiar un `vector` de un millón de textos solo para leerlo es un desperdicio: `const &` lo evita
y, además, garantiza que no se modifica.

## Intercambiar

```cpp
#include <iostream>

void intercambiar(int& a, int& b) {
    int temporal = a;
    a = b;
    b = temporal;
}

int main() {
    int x = 1;
    int y = 2;
    intercambiar(x, y);
    std::cout << x << " " << y << "\n";
}
```

```text
2 1
```

La biblioteca ya trae `std::swap`.

## Referencias colgantes

Nunca devuelvas una referencia a una variable local: deja de existir al terminar la función.

```cpp
const std::string& mal() {
    std::string texto = "hola";
    return texto;  // error: queda apuntando a algo que ya no existe
}

std::string bien() {
    std::string texto = "hola";
    return texto;  // devuelve el valor; el compilador evita la copia
}
```

Devolver por valor es barato. No uses referencias «para que sea más rápido».

Sigue con [Texto con `std::string`](texto.md).
