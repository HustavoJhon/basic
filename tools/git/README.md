# Git

Notas rápidas sobre control de versiones con Git.

Para trabajar con ramas y resolver conflictos, sigue con
[ramas y flujo de trabajo](ramas_y_flujo.md).

## Las cuatro zonas de Git

```text
Carpeta ──git add──▶ Staging ──git commit──▶ Repositorio ──git push──▶ Remoto
```

1. **Carpeta de trabajo:** los archivos que editas.
2. **Staging:** lo que entrará en el próximo commit.
3. **Repositorio local:** el historial en tu equipo.
4. **Remoto:** la copia compartida, por ejemplo en GitHub.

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

## Orden de lectura

### Fundamentos

1. [Control de versiones](../github/introduction/control_version.md): qué problema resuelve y qué tipos hay.

### Guardar cambios

2. [Ver qué ha cambiado](diferencias.md): status y diff antes de cada commit.

### Ramas

3. [Flujo de trabajo con ramas](ramas_y_flujo.md): el ciclo diario y las estrategias de equipo.
4. [Resolver conflictos](conflictos.md): leer las marcas y decidir el resultado.
5. [Guardar cambios a medias](stash.md): apartar el trabajo para atender otra cosa.

### Deshacer cambios

6. [Recuperar trabajo perdido](recuperar.md): encontrar commits que parecían borrados.

### GitHub

7. [Qué es GitHub](../github/README.md): en qué se diferencia de Git y qué añade.
8. [Remotos: fetch, pull y push](remotos.md): compartir commits sin pisar los de otros.
9. [Pull requests](../github/pull_requests_y_actions.md): proponer, revisar y fusionar cambios.
10. [Etiquetas y versiones](etiquetas.md): marcar qué código se publicó.
11. [Escribir un buen README](../github/style.md): formato y contenido de la portada de un proyecto.

### Automatización

12. [GitHub Actions](../github/actions.md): validar cada cambio de forma automática.
13. [Hooks](hooks.md): comprobaciones automáticas en tu equipo.

### Dominar el historial

14. [Investigar el historial](buscar.md): quién cambió algo, cuándo y qué commit lo rompió.
15. [Reescribir el historial](historial.md): cuándo es seguro y cuándo no.

## Referencia

- [On undoing, fixing, or removing commits in git](https://sethrobertson.github.io/GitFixUm/fixup.html#remove_last)
