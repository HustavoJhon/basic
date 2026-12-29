# TypeScript

JavaScript con tipos que se comprueban antes de ejecutar. Lo que corre al final es
JavaScript normal, en el navegador o en Node.js.

Conviene conocer antes los [fundamentos de JavaScript](../javascript/README.md): aquí
se explica lo que TypeScript añade.

## Orden de lectura

1. [Primeros pasos](primeros_pasos.md): instalar, comprobar y configurar un proyecto.
2. [Tipos básicos](tipos_basicos.md): inferencia, anotaciones, `any` y `unknown`.
3. [Arreglos, tuplas y literales](arreglos_tuplas_y_literales.md): colecciones y valores fijos.
4. [Interfaces y type](interfaces_y_type.md): describir la forma de un objeto.
5. [Uniones y narrowing](uniones_y_narrowing.md): valores que pueden ser de varios tipos.
6. [Funciones](funciones.md): parámetros, retorno y callbacks.
7. [Clases](clases.md): visibilidad, contratos y herencia.
8. [Genéricos](genericos.md): tipos con parámetros y utilidades como `Partial`.
9. [Módulos y configuración](modulos_y_configuracion.md): `import type`, librerías y `tsconfig`.
10. [Errores y validación](errores_y_validacion.md): `catch`, `Result` y datos externos.
11. [Asincronía](asincronia.md): `Promise<T>`, `fetch` y varias esperas a la vez.
12. [Tipos avanzados](tipos_avanzados.md): `keyof`, tipos mapeados y condicionales.

## Cómo probar los ejemplos

Cada bloque es un archivo completo. Con Node.js 24 o posterior se ejecuta sin compilar:

```bash
node ejemplo.ts            # ejecuta, sin comprobar los tipos
npx tsc --noEmit           # comprueba los tipos del proyecto
```
