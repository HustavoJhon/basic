# Reescribir el historial

Antes de compartir una rama puedes ordenar sus commits: juntar los que corrigen al anterior,
cambiar mensajes o quitar uno. No es mentir, es dejar una historia que se pueda leer.

> **La regla:** reescribe solo lo que nadie más ha usado. Reescribir crea commits nuevos con otro
> código; quien tuviera los antiguos acabará con los dos.

## El último commit

```bash
git init -q -b main practica && cd practica
echo "base" > app.txt && git add . && git commit -qm "Base"
git switch -qc buscador
echo "buscar" > buscar.txt && git add . && git commit -qm "Añade el buscdor"
git commit -q --amend -m "Añade el buscador"
git log --oneline -1
```

Para meter un archivo olvidado sin tocar el mensaje: `git add archivo` y
`git commit --amend --no-edit`.

## Rebase interactivo

`git rebase -i main` abre una lista con tus commits, del más viejo al más nuevo:

```text
pick   a1b2c3d Añade el buscador
fixup  b2c3d4e corrige una errata
reword c3d4e5f filtro
drop   d4e5f6a prueba
```

| Palabra | Hace |
|---|---|
| `pick` | lo deja igual |
| `reword` | cambia el mensaje |
| `squash` | lo une al anterior y junta los mensajes |
| `fixup` | lo une y descarta su mensaje |
| `edit` | se detiene ahí para cambiar algo |
| `drop` | lo quita |

Cambiar las líneas de orden cambia el orden de los commits.

## fixup automático

Marca la corrección al hacerla y deja que Git la coloque:

```bash
echo "buscar bien" > buscar.txt && git add .
git commit -q --fixup HEAD
echo "filtro" > filtro.txt && git add . && git commit -qm "Añade el filtro"
git log --oneline
GIT_SEQUENCE_EDITOR=true git rebase -q -i --autosquash main
git log --oneline
```

Había cuatro commits; ahora quedan tres y el arreglo está dentro de «Añade el buscador».

## Ponerse al día

```bash
git switch -q main && echo "nuevo" > otro.txt && git add . && git commit -qm "Avance en main"
git switch -q buscador
git rebase -q main
git log --oneline --graph
```

`rebase` vuelve a aplicar tus commits encima de `main`: la historia queda en línea recta.

## Copiar un solo commit

```bash
git switch -q main
git cherry-pick buscador
git log --oneline -1
```

Útil para llevar un arreglo a una versión antigua. Crea una copia, no lo mueve: si lo haces a
menudo, probablemente lo que falta es un `merge`.

## Si ya estaba publicada

Tu rama de un pull request se actualiza con `git push --force-with-lease`. En `main`, no se
reescribe: se añade un commit que deshace otro con `git revert`.

## Error común

Subir una contraseña y borrarla con un commit nuevo: sigue en el historial. Lo primero es
**anular esa contraseña**; después se limpia con `git filter-repo`.

Sigue con los [hooks](hooks.md).
