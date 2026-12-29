# Clases en TypeScript

Las clases son las de JavaScript con tipos y control de acceso. Las propiedades se
declaran con su tipo antes del constructor.

```typescript
class Cuenta {
  readonly titular: string;
  #saldo = 0;

  constructor(titular: string) {
    this.titular = titular;
  }

  ingresar(cantidad: number): void {
    if (cantidad <= 0) throw new RangeError("La cantidad debe ser positiva");
    this.#saldo += cantidad;
  }

  get saldo(): number {
    return this.#saldo;
  }
}

const cuenta = new Cuenta("Ada");
cuenta.ingresar(50);
console.log(cuenta.titular, cuenta.saldo); // Ada 50

// @ts-expect-error: saldo solo se puede leer
const cambiar = () => (cuenta.saldo = 1000);
```

## Visibilidad

| Modificador | Se accede desde |
|---|---|
| `public` (por defecto) | cualquier sitio |
| `protected` | la clase y sus subclases |
| `private` | la clase, solo según TypeScript |
| `#campo` | la clase, también al ejecutar |

`private` desaparece con el resto de los tipos; `#campo` es de JavaScript y protege de
verdad.

## Cumplir un contrato

`implements` comprueba que la clase tiene lo que pide la interfaz.

```typescript
interface Almacen {
  guardar(clave: string, valor: string): void;
  leer(clave: string): string | undefined;
}

class AlmacenEnMemoria implements Almacen {
  #datos = new Map<string, string>();

  guardar(clave: string, valor: string): void {
    this.#datos.set(clave, valor);
  }

  leer(clave: string): string | undefined {
    return this.#datos.get(clave);
  }
}

function recordarTema(almacen: Almacen): string {
  almacen.guardar("tema", "oscuro");
  return almacen.leer("tema") ?? "claro";
}

console.log(recordarTema(new AlmacenEnMemoria())); // oscuro
```

`recordarTema` depende de la interfaz, no de la clase. Se puede cambiar por otra que
guarde en disco, o por una falsa en las pruebas.

## Herencia y clases abstractas

Una clase abstracta no se puede crear: reúne lo común y deja huecos que rellenan sus
subclases.

```typescript
abstract class Empleado {
  protected readonly nombre: string;

  constructor(nombre: string) {
    this.nombre = nombre;
  }

  abstract sueldo(): number;

  resumen(): string {
    return `${this.nombre}: ${this.sueldo()}`;
  }
}

class PorHoras extends Empleado {
  readonly horas: number;

  constructor(nombre: string, horas: number) {
    super(nombre);
    this.horas = horas;
  }

  override sueldo(): number {
    return this.horas * 20;
  }
}

console.log(new PorHoras("Grace", 10).resumen()); // Grace: 200
```

`override` avisa si el método ya no existe en la clase base, por ejemplo tras
renombrarlo.

## Miembros estáticos

Pertenecen a la clase, no a cada objeto. Son útiles para ofrecer otras formas de crear.

```typescript
class Temperatura {
  readonly celsius: number;

  constructor(celsius: number) {
    this.celsius = celsius;
  }

  static desdeFahrenheit(grados: number): Temperatura {
    return new Temperatura(((grados - 32) * 5) / 9);
  }
}

console.log(Temperatura.desdeFahrenheit(212).celsius); // 100
```

## ¿Clase o función?

Una clase encaja cuando hay estado que proteger y operaciones sobre él. Para datos sin
comportamiento basta una [interfaz](interfaces_y_type.md), y para una operación suelta,
una función.

## Practica

1. Añade `retirar` a `Cuenta` y evita que el saldo quede negativo.
2. Crea `ConSueldoFijo`, otra subclase de `Empleado`, y recorre un arreglo con ambas.
3. Escribe otra clase que implemente `Almacen` y anote cada lectura en la consola.

Sigue con [genéricos](genericos.md).
