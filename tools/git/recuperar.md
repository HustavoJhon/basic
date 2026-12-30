# Recuperar trabajo perdido

Casi todo lo que llegó a estar en un commit se puede recuperar, aunque hayas borrado la rama o
usado `reset --hard`. Git conserva los commits sueltos durante semanas.

## reflog: el diario de HEAD

Cada vez que `HEAD` se mueve, Git lo apunta. `git log` cuenta la historia del proyecto; el
**reflog**, lo que has hecho **tú** en este equipo.

```bash
git init -q -b main practica && cd practica
for n in uno dos tres; do echo $n >> notas.txt; git add .; git commit -qm "Añade $n"; done

git reset -q --hard HEAD~2
cat notas.txt
git reflog
```

```text
uno
a1b2c3d HEAD@{0}: reset: moving to HEAD~2
e4f5a6b HEAD@{1}: commit: Añade tres
…
```

El commit «Añade tres» sigue ahí. Se vuelve a él con su código o con su posición:

```bash
git reset -q --hard HEAD@{1}
cat notas.txt
```

## Una rama borrada

```bash
git switch -qc idea
echo "idea" > idea.txt && git add . && git commit -qm "Una idea"
git switch -q main
git branch -D idea
git branch idea-recuperada HEAD@{1}
git log --oneline -1 idea-recuperada
```

Al borrarla, Git escribe el código del commit: `Deleted branch idea (was 9c0d1e2)`. Con él basta
`git branch idea 9c0d1e2`.

## Un archivo

| Quiero | Orden |
|---|---|
| descartar mis cambios sin guardar | `git restore notas.txt` |
| sacarlo del staging sin perderlos | `git restore --staged notas.txt` |
| la versión de hace dos commits | `git restore --source HEAD~2 notas.txt` |
| uno borrado hace tiempo | `git log --diff-filter=D -- ruta` y restaurar desde el commit anterior |

`git restore notas.txt` **no tiene vuelta atrás**: esos cambios nunca llegaron a Git.

## Lo que se preparó y se perdió

Si hiciste `git add` pero no commit, el contenido existe aunque nada lo nombre. `git fsck
--lost-found` lo busca y lo deja en `.git/lost-found/other`.

## Lo que no se puede

- Cambios que nunca pasaron por `add`, `stash` ni commit. Prueba el historial de tu editor.
- Commits sueltos que Git ya limpió: por defecto, a partir de 30 días.

## Error común

Seguir probando órdenes con los nervios del momento. Antes de nada, copia la carpeta entera,
`.git` incluida. Luego, `git reflog`.

Sigue con [remotos](remotos.md).
