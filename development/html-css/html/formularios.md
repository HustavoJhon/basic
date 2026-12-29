# Formularios en HTML

```html
<form action="/registro" method="post">
  <p>
    <label for="nombre">Nombre</label>
    <input type="text" id="nombre" name="nombre" autocomplete="name">
  </p>
  <p>
    <label for="correo">Correo</label>
    <input type="email" id="correo" name="correo" autocomplete="email">
  </p>
  <button type="submit">Crear cuenta</button>
</form>
```

- `action` es la dirección que recibe los datos.
- `method="get"` los pone en la URL: para búsquedas. `method="post"` los envía en el
  cuerpo: para todo lo que crea o cambia algo.
- `name` es el nombre con el que viaja cada dato. **Sin `name`, el campo no se envía.**

## label

Todo campo necesita una etiqueta. `for` debe coincidir con el `id`. Al pulsar sobre ella
se activa el campo, lo que agranda la zona para tocar en el móvil.

`placeholder` no la sustituye: desaparece al escribir. Úsalo solo para un ejemplo.

## Tipos de campo

| `type` | Para |
|---|---|
| `text` | texto corto |
| `email`, `tel`, `url` | el teclado adecuado en el móvil |
| `password` | oculta lo escrito |
| `number` | cantidades, con `min`, `max` y `step` |
| `date`, `time` | fechas y horas |
| `search` | búsquedas |
| `file` | archivos |
| `checkbox`, `radio` | opciones |
| `hidden` | un dato que no se muestra |

Para códigos postales o tarjetas usa `type="text"` con `inputmode="numeric"`: `number`
quitaría los ceros iniciales.

## Elegir

```html
<fieldset>
  <legend>Envío</legend>
  <label><input type="radio" name="envio" value="normal" checked> Normal</label>
  <label><input type="radio" name="envio" value="urgente"> Urgente</label>
</fieldset>

<label><input type="checkbox" name="boletin" value="si"> Recibir el boletín</label>

<label for="pais">País</label>
<select id="pais" name="pais">
  <option value="">Elige uno</option>
  <option value="es">España</option>
  <option value="pe">Perú</option>
</select>
```

- `radio`: una sola opción. Las del mismo grupo comparten `name`.
- `checkbox`: sí o no, o varias a la vez. Sin marcar, no se envía nada.
- `select`: muchas opciones en poco espacio. Con menos de cinco, `radio` es más cómodo.
- `<fieldset>` y `<legend>` dan nombre al grupo.

## Texto largo y sugerencias

```html
<label for="mensaje">Mensaje</label>
<textarea id="mensaje" name="mensaje" rows="5"></textarea>

<label for="ciudad">Ciudad</label>
<input type="text" id="ciudad" name="ciudad" list="ciudades">
<datalist id="ciudades">
  <option value="Lima"></option>
  <option value="Madrid"></option>
</datalist>
```

`<datalist>` sugiere, pero deja escribir otra cosa.

## Botones

| `type` | Hace |
|---|---|
| `submit` | envía el formulario; es el valor por defecto |
| `button` | nada por sí solo; para JavaScript |
| `reset` | borra lo escrito; evítalo |

Pon siempre el `type`. Un botón sin él dentro de un formulario lo envía, aunque solo
quisieras abrir un menú.

## Subir archivos

```html
<form action="/foto" method="post" enctype="multipart/form-data">
  <label for="foto">Foto de perfil</label>
  <input type="file" id="foto" name="foto" accept="image/png, image/jpeg">
  <button type="submit">Subir</button>
</form>
```

Sin ese `enctype` solo se envía el nombre del archivo.

## Autocompletar

`autocomplete` permite rellenar datos guardados: `name`, `email`, `tel`,
`street-address`, `current-password`, `new-password` o `one-time-code`. Ahorra tiempo y
errores.

## Ver lo que se envía

Con `method="get"`, los datos aparecen en la barra de direcciones:
`/buscar?q=teclado&orden=precio`. Con `post`, míralos en la pestaña Red del inspector.

Cómo recibirlos en el servidor está en [PHP: web y datos](../../php/web_y_datos.md).

## Practica

1. Haz un buscador con `method="get"` y mira la URL al enviarlo.
2. Haz un formulario de reserva con fecha, número de personas y comentarios.
3. Quita el `name` de un campo y comprueba que no llega.

Sigue con [validación de formularios](validacion_de_formularios.md).
