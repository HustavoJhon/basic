# Git

Notas rápidas sobre control de versiones con Git.

## Comandos útiles

```bash
# Ver historial
git log --oneline --graph --decorate

# Deshacer el último commit pero conservar cambios en staging
git reset --soft HEAD~1

# Deshacer el último commit y descartar cambios (destructivo)
git reset --hard HEAD~1

# Cambiar el mensaje del último commit (solo si no se ha publicado)
git commit --amend -m "Nuevo mensaje"

# Crear un commit con fecha específica
git commit -m "Mensaje" --date="2024-11-12T15:00:00"
```

## Reescribir historial publicado

Reescribir commits que ya se publicaron (por ejemplo con `git reset --hard` + `git push --force`) puede afectar a otras personas que trabajen sobre la misma rama. Úsalo solo cuando sepas el impacto.

## Referencia

- [On undoing, fixing, or removing commits in git](https://sethrobertson.github.io/GitFixUm/fixup.html#remove_last)
