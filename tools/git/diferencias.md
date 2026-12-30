# Ver qué ha cambiado: status y diff

Antes de cada commit conviene saber exactamente qué entra. `git status` dice **qué archivos**
cambiaron; `git diff`, **qué líneas**.

## Preparar un ejemplo

```bash
git init -q practica && cd practica
printf 'uno\ndos\ntres\n' > notas.txt
git add notas.txt && git commit -qm "Añade las notas"
printf 'uno\nDOS\ntres\n' > notas.txt
echo "nuevo" > tareas.txt
git status --short
```

```text
 M notas.txt
?? tareas.txt
```

La primera columna es el *staging* y la segunda, la carpeta. `M` es modificado, `A` añadido, `D`
borrado y `??`, desconocido para Git.

## Leer un diff

```bash
git diff
```

```text
@@ -1,3 +1,3 @@
 uno
-dos
+DOS
 tres
```

`-` es lo que había y `+` lo que hay. `@@ -1,3 +1,3 @@` indica dónde: tres líneas desde la 1.

## Tres comparaciones distintas

| Orden | Compara |
|---|---|
| `git diff` | la carpeta con el staging: lo que **aún no** has preparado |
| `git diff --staged` | el staging con el último commit: lo que **entrará** |
| `git diff HEAD` | la carpeta con el último commit: todo |

```bash
git add notas.txt
git diff
git diff --staged --stat
```

El primer `diff` ya no muestra nada: el cambio está preparado. Es la causa habitual de «mi diff
sale vacío».

## Entre commits y ramas

```bash
git commit -qm "Pone DOS en mayúsculas"
git diff HEAD~1 HEAD -- notas.txt
git show --stat HEAD
```

`main..rama` compara los dos extremos. `main...rama`, con tres puntos, enseña solo lo que aportó
la rama desde que se separó: es lo que muestra un pull request.

## Preparar solo una parte

`git add -p` recorre los cambios por trozos y pregunta en cada uno: `y` sí, `n` no, `s` dividir y
`q` salir. Permite separar en dos commits un arreglo y un cambio de formato hechos a la vez en
el mismo archivo.

## Más legible

- `git diff --word-diff`: palabra a palabra, ideal para textos.
- `git diff -w`: ignora los cambios de espacios.

## Error común

`git add .` sin mirar. Así acaban en el repositorio contraseñas, archivos temporales y
`console.log`. Antes de confirmar: `git diff --staged`.

Sigue con [ramas y flujo](ramas_y_flujo.md).
