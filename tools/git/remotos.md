# Remotos: fetch, pull y push

Un **remoto** es otra copia del repositorio, normalmente en GitHub. `origin` es solo el nombre
que recibe por costumbre el sitio del que se clonó.

Se puede practicar sin internet: una carpeta sirve de remoto.

```bash
git init -q --bare -b main central.git
git clone -q central.git ana 2>/dev/null
cd ana
echo "hola" > leeme.txt
git add . && git commit -qm "Primer commit"
git push -q -u origin main
git remote -v
cd .. && git clone -q central.git luis
```

`-u` une tu rama con la del remoto; a partir de ahí basta con `git push`.

## fetch no es pull

| Orden | Descarga | Cambia tu carpeta |
|---|---|---|
| `git fetch` | sí | no |
| `git pull` | sí | sí: `fetch` y después `merge` o `rebase` |

`origin/main` es **tu última foto** de la rama del servidor. Se actualiza con `fetch`; no se mira
el servidor cada vez.

```bash
cd ana && echo "cambio de Ana" >> leeme.txt && git commit -qam "Cambio de Ana" && git push -q
cd ../luis
git fetch -q
git status -sb
git log --oneline main..origin/main
git pull -q --ff-only
```

```text
## main...origin/main [behind 1]
c3d4e5f Cambio de Ana
```

## Cuando los dos avanzan

```bash
echo "cambio de Luis" > luis.txt && git add . && git commit -qm "Cambio de Luis"
cd ../ana && echo "más" > ana.txt && git add . && git commit -qm "Más de Ana" && git push -q
cd ../luis
git push || echo "rechazado"
git pull -q --rebase
git push -q
git log --oneline
```

El rechazo (*non-fast-forward*) protege el trabajo de Ana: tu copia no lo tiene. Se arregla
**trayéndolo**, nunca forzando. `--rebase` pone tu commit encima del suyo y evita un commit de
unión sin interés. Para que sea lo habitual:

```bash
git config --global pull.rebase true
```

## Ramas en el remoto

```text
git push -u origin mi-rama        publicarla
git push origin --delete mi-rama  borrarla allí
git fetch --prune                 olvidar las que ya no existen
```

## SSH o HTTPS

Con SSH creas una clave (`ssh-keygen -t ed25519`), subes la parte **pública** a GitHub y
compruebas con `ssh -T git@github.com`. Si sale `Permission denied (publickey)`, GitHub no conoce
tu clave o el agente no la tiene cargada (`ssh-add`). Con HTTPS, `gh auth login` guarda las
credenciales.

## Error común

`git push --force` en una rama compartida borra los commits que otros subieron. Si has reescrito
**tu** rama, usa `--force-with-lease`: se niega si alguien publicó algo que no has visto.

Sigue con [pull requests](../github/pull_requests_y_actions.md).
