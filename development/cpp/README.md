# C++

Un lenguaje compilado que permite controlar la memoria y el rendimiento sin renunciar a
herramientas de alto nivel. Se usa en videojuegos, navegadores, bases de datos, robótica
y programas que deben ser rápidos.

Estas 41 lecciones enseñan **C++ moderno (C++20)**: contenedores, punteros inteligentes y
algoritmos desde el principio. Los punteros y la memoria manual se explican, porque hay que
entenderlos, pero no son la forma habitual de trabajar.

## Qué necesitas

Un compilador reciente, g++ 13 o clang++ 17:

| Sistema | Instalar |
|---|---|
| Debian, Ubuntu | `sudo apt install g++ cmake gdb` |
| Fedora | `sudo dnf install gcc-c++ cmake gdb` |
| Arch | `sudo pacman -Syu gcc cmake gdb` |
| Windows | WSL, o MSYS2 con `mingw-w64-ucrt-x86_64-gcc` |

```bash
g++ -std=c++20 -Wall -Wextra -g -fsanitize=address,undefined main.cpp -o main
./main
```

Compila siempre así mientras aprendes: los avisos y los analizadores señalan errores que
de otra forma pasarían desapercibidos.

## Orden de lectura

### Fundamentos

1. [Qué es C++ y sus herramientas](primeros_pasos.md): características, compilador y estructura de un programa.
2. [Entrada y salida](entrada_salida.md): leer palabras, líneas y números, y dar formato.
3. [Variables y tipos](variables.md): tipos básicos, inicialización y constantes.
4. [Operadores y conversiones](operadores.md): división entera, conversiones y decimales.
5. [Condicionales](condicionales.md): decidir con if, switch y el operador condicional.
6. [Bucles](bucles.md): repetir y recorrer colecciones.

### Funciones y datos

7. [Funciones](funciones.md): parámetros, resultados, sobrecarga y recursividad.
8. [Referencias y paso de parámetros](referencias.md): copiar, compartir o solo leer.
9. [Texto con std::string](texto.md): buscar, cortar, convertir y separar.
10. [vector y array](vectores.md): la lista que usarás casi siempre.
11. [struct y enum class](structs.md): tus propios tipos de datos.
12. [Depurar y activar avisos](depurar.md): avisos, analizadores y depurador.

### Memoria

13. [Pila, montón y tiempo de vida](memoria.md): dónde vive cada dato y cuándo se destruye.
14. [Punteros](punteros.md): direcciones, nullptr, new y delete.
15. [Errores de memoria](errores_memoria.md): reconocerlos y evitarlos.

### Clases y recursos

16. [Clases](clases.md): datos con reglas que siempre se cumplen.
17. [Construir y copiar objetos](constructores.md): constructores, copia y regla de cero.
18. [RAII](raii.md): recursos ligados a la vida de un objeto.
19. [Punteros inteligentes](punteros_inteligentes.md): propiedad explícita sin delete.
20. [Semántica de movimiento](movimiento.md): entregar en lugar de copiar.
21. [Sobrecarga de operadores](operadores_propios.md): sumar, comparar e imprimir tus tipos.
22. [Herencia y polimorfismo](herencia.md): tratar igual a objetos distintos.

### Biblioteca estándar

23. [Contenedores](contenedores.md): mapas, conjuntos, pilas y colas.
24. [Iteradores](iteradores.md): posiciones, rangos y cuándo dejan de valer.
25. [Lambdas](lambdas.md): funciones escritas donde se usan.
26. [Algoritmos](algoritmos.md): ordenar, buscar, contar y transformar sin bucles.
27. [Ranges y vistas](ranges.md): encadenar pasos y ordenar por un campo.
28. [optional, variant y vistas](vocabulario.md): decir con el tipo qué puede ocurrir.

### Programación genérica

29. [Plantillas](plantillas.md): código para cualquier tipo.
30. [Conceptos](conceptos.md): qué debe cumplir un tipo.
31. [Calcular al compilar](constexpr.md): constexpr, static_assert e if constexpr.

### Programas reales

32. [Errores y excepciones](excepciones.md): lanzar, capturar y cuándo no hacerlo.
33. [Archivos](archivos.md): leer, escribir y recorrer carpetas.
34. [Varios archivos](varios_archivos.md): cabeceras, enlazado y espacios de nombres.
35. [CMake y dependencias](cmake.md): describir y construir un proyecto.
36. [Pruebas](pruebas.md): comprobar los límites de forma automática.

### Concurrencia y rendimiento

37. [Hilos y tareas](hilos.md): hacer varias cosas a la vez.
38. [Compartir datos entre hilos](sincronizacion.md): mutex, atomic y condiciones de carrera.
39. [Rendimiento](rendimiento.md): medir, elegir el algoritmo y cuidar la memoria.

### Proyectos

40. [Inventario](proyecto_inventario.md): clases, contenedores y errores en un programa completo.
41. [Planificador de tareas](proyecto_planificador.md): un grafo de dependencias, en orden y en paralelo.

Los conceptos y ejercicios de cada lección están en BASIC, en la sección Code Lab.

## Referencias

- [cppreference](https://es.cppreference.com/): la referencia completa.
- [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines): buenas prácticas.
- [Compiler Explorer](https://godbolt.org/): probar código y compiladores en el navegador.
