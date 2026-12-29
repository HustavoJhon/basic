# Operadores y conversiones

| Grupo | Operadores |
|---|---|
| Aritméticos | `+ - * / %` |
| Comparación | `== != < > <= >=` |
| Lógicos | `&&`, `\|\|`, `!` |
| Asignación | `= += -= *= /=` |
| Incremento | `++ --` |

## La división entera

```cpp
#include <iostream>

int main() {
    std::cout << 7 / 2 << " " << 7 % 2 << " " << 7 / 2.0 << " " << -7 / 2 << "\n";
}
```

```text
3 1 3.5 -3
```

Entre dos enteros se descartan los decimales. Para obtenerlos, uno de los dos debe ser `double`.
Dividir un entero entre cero es comportamiento indefinido y suele cerrar el programa.

## Convertir de forma explícita

```cpp
#include <iostream>

int main() {
    int aprobados = 7;
    int total = 9;
    double porcentaje = 100.0 * aprobados / total;
    int redondeado = static_cast<int>(porcentaje + 0.5);
    std::cout << porcentaje << " " << redondeado << "\n";
}
```

```text
77.7778 78
```

`static_cast<int>` descarta los decimales. Se prefiere a la forma antigua, `(int)porcentaje`,
porque se ve y se busca con facilidad.

## Mezclar con y sin signo

```cpp
#include <iostream>

int main() {
    int deuda = -1;
    unsigned int limite = 10;
    std::cout << (deuda < limite) << "\n";
}
```

```text
0
```

¡Sale falso! Al comparar, `-1` se convierte en un número sin signo enorme. `-Wall -Wextra` lo
avisa. La solución es usar tipos con signo, o `std::cmp_less(deuda, limite)`, de `<utility>`.

## Los decimales son aproximados

```cpp
#include <cmath>
#include <iostream>

int main() {
    double suma = 0.1 + 0.2;
    std::cout << (suma == 0.3) << " " << (std::abs(suma - 0.3) < 1e-9) << "\n";
}
```

```text
0 1
```

Compara los `double` con un margen, nunca con `==`.

## Cortocircuito

`&&` y `||` dejan de evaluar en cuanto conocen el resultado. Esto es seguro aunque `total` sea 0:

```cpp
int suma = 30;
int total = 4;
if (total != 0 && suma / total > 5) { /* … */ }
```

`++i` suma y devuelve el valor nuevo; `i++` devuelve el antiguo. Si no usas el resultado, da
igual, y por costumbre se escribe `++i`.

Sigue con [Condicionales](condicionales.md).
