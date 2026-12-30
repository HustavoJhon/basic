# Investigar el historial

El historial responde a «¿quién cambió esto, cuándo y por qué?». Se nota mucho la diferencia
cuando los mensajes de commit son buenos.

```bash
git init -q -b main practica && cd practica
for n in 1 2 3 4 5 6 7 8; do
  [ $n -lt 6 ] && echo "total = precio * 2" > calc.txt || echo "total = precio * 3" > calc.txt
  echo "línea $n" >> diario.txt
  git add . && git commit -qm "Cambio $n"
done
```

## Filtrar con log

```bash
git log --oneline -3
git log --oneline --grep "Cambio 6"
git log --oneline -- calc.txt
git log --oneline -S "precio * 3"
```

| Opción | Encuentra los commits |
|---|---|
| `--author ana` | de una persona |
| `--since "2 weeks ago"` | recientes |
| `-- ruta` | que tocaron un archivo |
| `--follow -- ruta` | aunque se haya renombrado |
| `-S "texto"` | que **añadieron o quitaron** ese texto |
| `-G "expresión"` | cuyas líneas cambiadas coinciden |
| `-L :función:archivo` | la vida de una función |

`-S` es la mejor para saber cuándo apareció o desapareció algo.

## blame: quién escribió cada línea

```bash
git blame -s calc.txt
```

Da el último commit que tocó cada línea. Después, `git show <commit>` cuenta el contexto. Con
`-w -C` se ignoran los cambios de espacios y se sigue el código que se movió desde otro archivo.

No es para buscar culpables: es para encontrar la explicación.

## bisect: cuándo se rompió

Si antes funcionaba y ahora no, Git busca el commit culpable por mitades. Entre 1000 commits
bastan unas diez pruebas.

```bash
git bisect start HEAD HEAD~7
git bisect run grep -q "precio \* 2" calc.txt
git bisect reset
```

```text
… is the first 'bad' commit
    Cambio 6
```

A mano, se prueba cada parada y se responde `git bisect good` o `git bisect bad`. Con `run`, la
orden decide sola: 0 es bueno y cualquier otro número, malo (125 significa «no se puede probar,
salta»).

## Buscar en el código

`git grep -n "precio"` solo mira los archivos del repositorio, así que no pierde el tiempo en
`node_modules`. También busca en el pasado: `git grep "precio" HEAD~5`.

## Error común

`bisect` no sirve si muchos commits intermedios no compilan. Es una razón práctica para que
**cada commit deje el proyecto funcionando**.

Sigue con [reescribir el historial](historial.md).
