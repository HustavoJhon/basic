# Programación orientada a objetos

Organiza el programa en objetos que reúnen **datos** (propiedades) y
**comportamiento** (métodos).

## Clase y objeto

La clase es el molde; el objeto, cada pieza que sale de él.

```js
class Persona {
  constructor(nombre) {
    this.nombre = nombre;
  }
  saludar() {
    return `Soy ${this.nombre}`;
  }
}

const ada = new Persona("Ada");
console.log(ada.saludar()); // Soy Ada
```

## Los cuatro pilares

### 1. Encapsulamiento: proteger los datos

```js
class Cuenta {
  #saldo = 0; // privado: no se puede tocar desde fuera
  depositar(monto) {
    if (monto <= 0) throw new Error("Monto no válido");
    this.#saldo += monto;
  }
  get saldo() {
    return this.#saldo;
  }
}

const cuenta = new Cuenta();
cuenta.depositar(50);
console.log(cuenta.saldo); // 50
```

### 2. Abstracción: mostrar solo lo necesario

Quien usa `cuenta.depositar(50)` no necesita saber cómo se guarda el saldo.

### 3. Herencia: partir de otra clase

```js
class Animal {
  constructor(nombre) { this.nombre = nombre; }
  sonido() { return "..."; }
}
class Perro extends Animal {
  constructor(nombre, raza) {
    super(nombre); // obligatorio antes de usar this
    this.raza = raza;
  }
  sonido() { return "Guau"; }
}
class Gato extends Animal {
  sonido() { return "Miau"; }
}

// 4. Polimorfismo: el mismo mensaje, distinta respuesta
for (const animal of [new Perro("Firu", "Bulldog"), new Gato("Michi")]) {
  console.log(`${animal.nombre}: ${animal.sonido()}`);
}
```

### 4. Polimorfismo: responder cada uno a su manera

El ciclo anterior llama a `sonido()` sin preguntar qué animal es.

## Métodos estáticos

Pertenecen a la clase, no a cada objeto.

```js
class Temperatura {
  static aFahrenheit(c) { return c * 9 / 5 + 32; }
}
console.log(Temperatura.aFahrenheit(100)); // 212
```

## Prototipos: lo que hay debajo

En JavaScript `class` es una sintaxis cómoda sobre los **prototipos**: los métodos
se guardan una sola vez y todos los objetos los comparten.

```js
class Coche { arrancar() {} }
console.log(new Coche().arrancar === new Coche().arrancar); // true
```

## Herencia o composición

- **Herencia:** «es un». Un perro es un animal.
- **Composición:** «tiene un». Un coche tiene un motor.

Ante la duda, prefiere composición: crea menos dependencia entre clases.

## Practica

1. Una clase `Rectangulo` con `area()` y `perimetro()`.
2. Un `Carrito` que agregue productos, los quite y calcule el total.

Sigue con [principios SOLID](../../../arquitecture/solid.md) y
[patrones de diseño](../../../arquitecture/patrones_diseno.md).
