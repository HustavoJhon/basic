# Validación de formularios en HTML

El navegador puede comprobar los datos antes de enviarlos, sin JavaScript.

```html
<form action="/registro" method="post">
  <p>
    <label for="usuario">Usuario</label>
    <input type="text" id="usuario" name="usuario" required minlength="3" maxlength="20">
  </p>
  <p>
    <label for="correo">Correo</label>
    <input type="email" id="correo" name="correo" required autocomplete="email">
  </p>
  <p>
    <label for="edad">Edad</label>
    <input type="number" id="edad" name="edad" min="18" max="120">
  </p>
  <button type="submit">Registrarme</button>
</form>
```

Si algo no cumple, el formulario no se envía y se señala el primer campo con error.

| Atributo | Exige |
|---|---|
| `required` | que no esté vacío |
| `minlength`, `maxlength` | una longitud |
| `min`, `max` | un rango de números o fechas |
| `step` | múltiplos; `step="0.01"` para céntimos |
| `pattern` | una expresión regular |
| `type="email"`, `type="url"` | un formato |

Un campo vacío solo falla si es `required`: las demás reglas se aplican a lo que se
escribe.

## Un formato propio

```html
<label for="codigo">Código de producto</label>
<input
  type="text"
  id="codigo"
  name="codigo"
  pattern="[A-Z]{3}-[0-9]{4}"
  aria-describedby="codigo-ayuda"
  title="Tres letras mayúsculas, un guion y cuatro números">
<p id="codigo-ayuda">Por ejemplo, ABC-1234.</p>
```

La ayuda va siempre a la vista, no solo cuando hay un error. `aria-describedby` la
relaciona con el campo para que se lea al entrar en él.

No seas más estricto de lo necesario: hay nombres de dos letras, con apóstrofos o de una
sola palabra, y teléfonos con prefijos distintos.

## Dar estilo a los errores

`:user-invalid` se activa después de que la persona haya tocado el campo. `:invalid` lo
marcaría en rojo antes de escribir nada.

```css
input:user-invalid {
  border-color: #b00020;
  outline-color: #b00020;
}

input:user-valid {
  border-color: #1b7f3b;
}
```

No uses solo el color: añade un texto o un icono.

## Mensajes propios

Con un poco de JavaScript se cambia el texto o se comprueban dos campos a la vez.

```html
<form id="alta" action="/alta" method="post">
  <label for="clave">Contraseña</label>
  <input type="password" id="clave" name="clave" required minlength="12" autocomplete="new-password">

  <label for="repetir">Repítela</label>
  <input type="password" id="repetir" name="repetir" required autocomplete="new-password">

  <button type="submit">Crear</button>
</form>

<script>
  const clave = document.querySelector("#clave");
  const repetir = document.querySelector("#repetir");

  function comparar() {
    const iguales = clave.value === repetir.value;
    repetir.setCustomValidity(iguales ? "" : "Las contraseñas no coinciden");
  }

  clave.addEventListener("input", comparar);
  repetir.addEventListener("input", comparar);
</script>
```

Un texto en `setCustomValidity` bloquea el envío; uno vacío lo permite.

## Un buen mensaje de error

- Dice qué pasa y cómo arreglarlo: «Escribe la fecha como 31/12/2026», no «Error».
- Aparece junto al campo.
- Conserva lo que ya se había escrito.

## El servidor valida siempre

Lo anterior ayuda a quien rellena el formulario, pero **no protege**. Cualquiera puede
quitar `required` en el inspector o enviar los datos sin pasar por la página. El servidor
tiene que repetir todas las comprobaciones.

## Practica

1. Valida un formulario de reserva: fecha desde hoy y entre 1 y 8 personas.
2. Escribe un `pattern` para un código postal de cinco cifras.
3. Salta tu propia validación desde el inspector.

Sigue con [multimedia](multimedia.md).
