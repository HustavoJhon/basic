# Módulos y configuración en TypeScript

Cada archivo con `import` o `export` es un módulo: lo que declara es privado salvo que
lo exporte.

## Exportar e importar

`precio.ts`:

```typescript
export interface Producto {
  nombre: string;
  precio: number;
}

export function conImpuesto(producto: Producto, impuesto = 0.18): number {
  return producto.precio * (1 + impuesto);
}
```

`main.ts`:

```typescript
import { conImpuesto, type Producto } from "./precio.ts";

const teclado: Producto = { nombre: "Teclado", precio: 100 };
console.log(conImpuesto(teclado).toFixed(2)); // 118.00
```

- La ruta relativa empieza por `./` o `../`; sin eso, se busca un paquete instalado.
- `type` delante de `Producto` indica que solo se usa como tipo y que esa parte se
  puede borrar. Al ejecutar `.ts` directamente en Node.js es obligatorio.

## Librerías y sus tipos

Muchas librerías traen sus tipos. Para las que no, suele haber un paquete `@types`:

```bash
npm install express
npm install --save-dev @types/express
```

Los paquetes `@types` van en las dependencias de desarrollo: al ejecutar no se usan.

## tsconfig.json

Una configuración para un proyecto que se ejecuta directamente con Node.js:

```json
{
  "compilerOptions": {
    "target": "es2024",
    "module": "nodenext",
    "types": ["node"],
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "noEmit": true,
    "allowImportingTsExtensions": true,
    "erasableSyntaxOnly": true,
    "verbatimModuleSyntax": true
  },
  "include": ["src"]
}
```

| Opción | Para |
|---|---|
| `target` | versión de JavaScript que se puede usar |
| `module` | cómo se resuelven los `import` |
| `strict` | todas las comprobaciones importantes |
| `noUncheckedIndexedAccess` | avisar de que `lista[0]` puede no existir |
| `noEmit` | comprobar sin generar archivos |
| `allowImportingTsExtensions` | escribir `./precio.ts` en los `import` |
| `erasableSyntaxOnly` | rechazar lo que Node.js no sabe quitar, como `enum` |
| `verbatimModuleSyntax` | exigir `type` en los imports de tipos |

Para usar `import` en Node.js, `package.json` debe incluir `"type": "module"`.

Si trabajas con Vite, Next.js u otra herramienta, usa el `tsconfig.json` que genera.

## Scripts del proyecto

En `package.json`:

```json
{
  "type": "module",
  "scripts": {
    "dev": "node --watch src/main.ts",
    "check": "tsc --noEmit",
    "test": "node --test"
  }
}
```

`npm run check` debería pasar antes de cada commit, y también en la integración
continua.

## Una estructura para empezar

```text
mi-proyecto/
├── package.json
├── tsconfig.json
└── src/
    ├── main.ts          # punto de entrada
    ├── precio.ts        # lógica
    └── precio.test.ts   # pruebas junto a lo que prueban
```

## Practica

1. Separa un ejercicio anterior en dos módulos.
2. Quita `type` del import de `Producto` y mira qué dicen `tsc` y `node`.
3. Escribe `precio.test.ts` con `node:test` y `node:assert/strict`.

Sigue con [errores y validación](errores_y_validacion.md).
