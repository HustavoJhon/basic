# Guardar cambios a medias con stash

Estás a mitad de algo y tienes que arreglar un fallo urgente en otra rama. `git stash` aparta
tus cambios y deja la carpeta limpia; después los recuperas.

```bash
git init -q -b main practica && cd practica
echo "base" > app.txt
git add . && git commit -qm "Base"

echo "a medias" >> app.txt
echo "borrador" > nuevo.txt
git stash push -u -m "buscador a medias"
git status --short
git stash list
```

```text
stash@{0}: On main: buscador a medias
```

`git status` no muestra nada: la carpeta está como en el último commit.

> Sin `-u`, los archivos **nuevos** no se guardan y se quedan en la carpeta.

## Recuperar

```bash
git stash show -p stash@{0}
git stash pop
git status --short
```

| Orden | Hace |
|---|---|
| `git stash pop` | los aplica y los quita de la lista |
| `git stash apply` | los aplica y los conserva |
| `git stash drop stash@{1}` | borra uno |
| `git stash branch arreglo` | crea una rama desde donde se guardaron y los aplica |

Si al aplicarlos hay un conflicto, se resuelve como cualquier otro, y `pop` **no** borra la
entrada: hazlo tú al terminar.

## La alternativa: worktree

Si los cambios son muchos o el arreglo es largo, es más cómodo tener **otra carpeta** del mismo
repositorio con otra rama:

```bash
git worktree add -q ../urgente -b arreglo
ls ..
git worktree list
git worktree remove ../urgente
```

No hay que apartar nada, y cada carpeta conserva sus dependencias y su editor abierto.

## Error común

Usarlo como almacén. Dentro de un mes nadie sabe qué hay en `stash@{7}`, no se sube al remoto y
es fácil perderlo. Si va a durar más de un rato, haz un commit en una rama:

```text
git switch -c borrador-buscador
git commit -am "WIP: buscador a medias"
```

Sigue con [recuperar trabajo perdido](recuperar.md).
