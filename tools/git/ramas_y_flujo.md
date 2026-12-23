# Ramas y flujo de trabajo

## 1. El ciclo diario

```bash
git switch main
git pull
git switch -c feat/buscador     # rama nueva
# ... editar ...
git add src/buscador.js
git commit -m "feat: add product search"
git push -u origin feat/buscador
```

Después se abre un
[pull request](../github/pull_requests_y_actions.md) y, una vez fusionado, se borra
la rama con `git branch -d feat/buscador`.

## 2. Merge o rebase

```text
merge:   A──B──────M      conserva las dos líneas y añade un commit de unión
          └──C──D──┘

rebase:  A──B──C'──D'     copia tus commits encima de main: historia lineal
```

| | Merge | Rebase |
|---|---|---|
| Historial | Fiel a lo que pasó | Lineal y limpio |
| ¿Reescribe commits? | No | Sí |

**Regla de oro:** no hagas rebase de commits que otras personas ya usan.

## 3. Resolver un conflicto

Aparece cuando dos ramas cambian las mismas líneas:

```text
<<<<<<< HEAD
const iva = 0.18;
=======
const iva = 0.21;
>>>>>>> feat/impuestos
```

1. `git status` muestra los archivos en conflicto.
2. Deja el código correcto y borra las tres marcas.
3. Ejecuta las pruebas.
4. `git add archivo` y `git commit` (o `git rebase --continue`).

Para cancelar: `git merge --abort` o `git rebase --abort`.

## 4. Deshacer: qué usar

| Quiero… | Comando |
|---|---|
| Descartar cambios de un archivo (se pierden) | `git restore archivo` |
| Sacarlo del staging | `git restore --staged archivo` |
| Anular un commit ya publicado | `git revert <hash>` |
| Guardar cambios un momento | `git stash` y `git stash pop` |
| Encontrar un commit «perdido» | `git reflog` |

## 5. Mensajes de commit

El formato *Conventional Commits* es `tipo: descripción`:

| Tipo | Para |
|---|---|
| `feat` | Funcionalidad nueva |
| `fix` | Corrección de un error |
| `docs` | Documentación |
| `refactor` | Cambiar código sin cambiar su comportamiento |
| `test` | Pruebas |
| `chore` | Mantenimiento |

Un commit, un cambio. Si el mensaje necesita una «y», quizá sean dos.

## 6. Estrategias de ramas

1. **GitHub Flow:** `main` y ramas cortas con pull request. Sirve para casi todo.
2. **Trunk-based:** ramas de horas, integradas varias veces al día. Pide buenas
   pruebas automáticas.
3. **Git Flow:** añade `develop`, `release` y `hotfix`. Para productos con
   versiones publicadas.

## 7. `.gitignore`

```text
node_modules/
target/
.env
```

No afecta a archivos que ya estaban en Git. Para esos: `git rm --cached archivo`.
