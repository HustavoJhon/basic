# Etiquetas y versiones

Una rama se mueve con cada commit. Una **etiqueta** señala siempre el mismo: sirve para marcar
qué código se publicó como 1.0.0.

```bash
git init -q -b main practica && cd practica
echo "v1" > app.txt && git add . && git commit -qm "Primera versión"
git tag -a v1.0.0 -m "Primera versión pública"
echo "v2" > app.txt && git commit -qam "Añade el buscador"
git tag
git describe
```

```text
v1.0.0
v1.0.0-1-g5d6e7f8
```

`git describe` dice dónde estás: un commit después de `v1.0.0`. Es útil para enseñar la versión
dentro del programa.

`-a` crea una etiqueta **anotada**, con autor, fecha y mensaje. Sin ella es solo un nombre;
para versiones, usa siempre las anotadas.

## Publicarlas

`git push` no las sube:

```text
git push origin v1.0.0       una
git push --follow-tags       los commits y sus etiquetas anotadas
```

## Qué número poner

El **versionado semántico** da significado a `MAYOR.MENOR.PARCHE`:

| Cambio | De 1.4.2 a |
|---|---|
| arreglas un error | 1.4.3 |
| añades algo sin romper lo anterior | 1.5.0 |
| quien lo usa tiene que cambiar su código | 2.0.0 |

Antes de la 1.0.0 todo puede cambiar. `2.0.0-beta.1` es una versión previa.

## Ver qué entró

```bash
git log --oneline v1.0.0..HEAD
git diff --stat v1.0.0 HEAD
git switch -q --detach v1.0.0 && cat app.txt
git switch -q main
```

Al colocarte en una etiqueta quedas en `detached HEAD`: puedes mirar y probar, pero los commits
que hagas no estarán en ninguna rama. Para arreglar una versión antigua, crea una desde ella:
`git switch -c arreglo-1.0 v1.0.0`.

## En GitHub

Un **release** es una etiqueta con notas y archivos para descargar. Con la herramienta `gh`:

```text
gh release create v1.0.0 --generate-notes
```

## Error común

Mover una etiqueta ya publicada. Quien la descargó tendrá otro código con el mismo nombre. Si
salió mal, publica la 1.0.1.

Sigue con [GitHub Actions](../github/actions.md).
