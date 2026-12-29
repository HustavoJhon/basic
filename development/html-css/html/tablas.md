# Tablas en HTML

Son para datos que se leen cruzando filas y columnas: horarios, precios, resultados. No
para colocar partes de la página; de eso se encargan [Flexbox](../css/flexbox.md) y
[Grid](../css/grid.md).

```html
<table>
  <caption>Horario de la tienda</caption>
  <thead>
    <tr>
      <th scope="col">Día</th>
      <th scope="col">Abre</th>
      <th scope="col">Cierra</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <th scope="row">Lunes</th>
      <td>9:00</td>
      <td>20:00</td>
    </tr>
    <tr>
      <th scope="row">Sábado</th>
      <td>10:00</td>
      <td>14:00</td>
    </tr>
  </tbody>
</table>
```

| Etiqueta | Qué es |
|---|---|
| `<caption>` | el título de la tabla; va la primera |
| `<thead>`, `<tbody>`, `<tfoot>` | cabecera, datos y pie |
| `<tr>` | una fila |
| `<th>` | una celda de cabecera |
| `<td>` | una celda de datos |

`scope` dice si una cabecera es de su columna (`col`) o de su fila (`row`). Con él, un
lector de pantalla anuncia «Lunes, Abre, 9:00» y no un número suelto.

## Unir celdas

`colspan` ocupa varias columnas y `rowspan`, varias filas. Las celdas ocupadas no se
escriben.

```html
<table>
  <caption>Gastos del trimestre</caption>
  <thead>
    <tr>
      <th scope="col">Área</th>
      <th scope="col">Mes</th>
      <th scope="col">Importe</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <th scope="rowgroup" rowspan="2">Oficina</th>
      <td>Enero</td>
      <td>120 €</td>
    </tr>
    <tr>
      <td>Febrero</td>
      <td>90 €</td>
    </tr>
  </tbody>
  <tfoot>
    <tr>
      <th scope="row" colspan="2">Total</th>
      <td>210 €</td>
    </tr>
  </tfoot>
</table>
```

Todas las filas deben sumar las mismas columnas contando las unidas. Cuantas menos
uniones, más fácil es de entender y de mantener.

## Un estilo básico

El borde y el espacio se ponen con CSS:

```css
table {
  border-collapse: collapse;
}

th,
td {
  padding: 0.5rem 0.75rem;
  border-bottom: 1px solid #ccc;
  text-align: start;
}

td:last-child {
  text-align: end;
  font-variant-numeric: tabular-nums;
}
```

`border-collapse` une los bordes de celdas vecinas. Las cifras se alinean a la derecha y
con `tabular-nums` ocupan todas lo mismo, para compararlas de un vistazo.

## Tablas anchas en el móvil

Una tabla no se puede encoger sin límite. Lo más sencillo es que se desplace dentro de
su propio contenedor, sin mover el resto de la página:

```html
<section class="tabla-ancha" aria-label="Resultados por mes" tabindex="0">
  <table>
    <caption>Resultados por mes</caption>
    <thead>
      <tr>
        <th scope="col">Enero</th>
        <th scope="col">Febrero</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <td>12</td>
        <td>15</td>
      </tr>
    </tbody>
  </table>
</section>
```

```css
.tabla-ancha {
  overflow-x: auto;
}
```

`tabindex="0"` permite desplazarla con el teclado.

## Practica

1. Haz la tabla de tu horario semanal, con días en columnas y horas en filas.
2. Añade una factura con tres productos y el total en `<tfoot>`.
3. Busca una lista de esta ruta que se entendería mejor como tabla, y al revés.

Sigue con [HTML semántico](html_semantico.md).
