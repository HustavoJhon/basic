# Resolver conflictos

Un conflicto aparece cuando dos ramas cambian **las mismas líneas** de forma distinta. Git no
sabe cuál quieres y te lo pregunta. No se ha roto nada ni se ha perdido nada.

## Provocar uno

```bash
git init -q -b main practica && cd practica
echo "precio: 10" > tienda.txt
git add . && git commit -qm "Precio inicial"

git switch -qc oferta
echo "precio: 8" > tienda.txt
git commit -qam "Baja el precio"

git switch -q main
echo "precio: 12" > tienda.txt
git commit -qam "Sube el precio"

git merge oferta || cat tienda.txt
```

```text
CONFLICT (content): Merge conflict in tienda.txt
Automatic merge failed; fix conflicts and then commit the result.
<<<<<<< HEAD
precio: 12
=======
precio: 8
>>>>>>> oferta
```

Encima de `=======` está lo tuyo (la rama en la que estás) y debajo, lo que llega.

## Resolverlo

1. Edita el archivo hasta que quede **como debe ser**. Puede ser una versión, la otra o una
   mezcla.
2. Borra las tres marcas.
3. `git add` para decir que está resuelto y `git commit` para terminar.

```bash
echo "precio: 9" > tienda.txt
git add tienda.txt
git commit -qm "Une la oferta con el precio nuevo"
git log --oneline --graph
```

## Ver el original

Muchas veces no se entiende un conflicto sin saber qué había antes. Con esta opción, Git añade
una tercera sección con la versión común:

```bash
git config --global merge.conflictStyle zdiff3
```

## Quedarse con un lado entero

```text
git checkout --ours   -- package-lock.json     la mía
git checkout --theirs -- package-lock.json     la que llega
```

> En un `rebase` se invierten: `ours` es la rama sobre la que te colocas y `theirs`, tus
> commits.

En los archivos generados, como `package-lock.json`, no se edita a mano: se elige uno y se
vuelve a ejecutar la herramienta que lo genera.

## Marcha atrás

```text
git merge --abort      como si no hubieras empezado
git rebase --abort
```

## Tener menos

- Ramas cortas, de uno o dos días, y traer `main` a menudo.
- No mezclar un cambio de formato de todo el archivo con uno de contenido.
- `git config --global rerere.enabled true`: Git recuerda cómo resolviste un conflicto y repite
  la solución si vuelve a salir.

## Error común

Resolver sin compilar ni pasar las pruebas. Que no queden marcas solo significa que el texto está
bien, no el programa. También hay conflictos **sin aviso**: tú renombras una función y otra
persona añade una llamada con el nombre antiguo en otro archivo.

Sigue con [stash](stash.md).
