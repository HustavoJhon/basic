# Inyección de dependencias

Una dependencia es algo que tu código necesita para trabajar: una base de datos, un reloj,
un servicio de correo. **Inyectarla** es recibirla desde fuera en lugar de crearla dentro.

## El problema

```js
class RegistroRigido {
  crear(nombre) {
    const correo = new CorreoSMTP("smtp.empresa.com"); // la crea él mismo
    correo.enviar(nombre, "Bienvenido");
  }
}
```

No se puede probar sin mandar correos reales ni cambiar de proveedor sin editar la clase.

## La solución

```js
class Registro {
  constructor(correo) {
    this.correo = correo; // se la dan
  }

  crear(nombre) {
    this.correo.enviar(nombre, "Bienvenido");
    return { nombre };
  }
}

// En las pruebas, un doble que solo apunta lo que se le pide.
class CorreoFalso {
  enviados = [];
  enviar(destino, texto) {
    this.enviados.push(`${destino}: ${texto}`);
  }
}

const correo = new CorreoFalso();
new Registro(correo).crear("Ada");
console.log(correo.enviados); // [ 'Ada: Bienvenido' ]
```

`Registro` ya no sabe si detrás hay SMTP, una cola o una prueba.

## Tres formas de inyectar

| Forma | Cuándo |
|---|---|
| Por constructor | la normal: el objeto no existe sin lo que necesita |
| Por parámetro | solo un método la usa, por ejemplo la fecha actual |
| Por propiedad | evítala: el objeto puede quedar a medias |

## La raíz de composición

En algún sitio hay que crear los objetos reales. Ese sitio debe ser **uno solo**, al
arrancar el programa:

```text
main
 ├─ correo   = CorreoSMTP(configuración)
 ├─ usuarios = UsuariosPostgres(conexión)
 └─ registro = Registro(correo, usuarios)
```

El resto del código solo recibe piezas ya montadas.

## Contenedores

Un **contenedor** (ASP.NET, Spring, Laravel o NestJS traen uno) hace ese montaje por ti:
registras qué clase cumple cada contrato y él crea lo que haga falta. También decide cuánto
vive cada objeto:

- **Transitorio:** uno nuevo cada vez.
- **Por petición:** el mismo durante una petición web.
- **Único:** uno para toda la aplicación.

Es una comodidad, no un requisito: la técnica funciona igual pasando los objetos a mano.

## Errores comunes

- **Inyectar el contenedor entero** y pedirle cosas desde dentro. Vuelve a esconder las
  dependencias que se querían hacer visibles.
- **Un objeto único que guarda uno de petición.** Seguirá usando datos de un usuario que ya
  se fue.
- **Ocho parámetros en el constructor.** No sobra la inyección: la clase hace demasiado.

Sigue con los [patrones de diseño](patrones_diseno.md).
