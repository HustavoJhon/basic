# Objetos

Un objeto es una colección de pares clave/valor.

```js
const persona = {
  nombre: "Ada",
  edad: 36,
  activa: true,
};

console.log(persona.nombre); // Ada
persona.edad = 37;           // modificar propiedad
persona.pais = "UK";         // agregar propiedad
```

- Las claves suelen ser strings (o Symbols).
- Los valores pueden ser de cualquier tipo, incluso otros objetos o funciones.
