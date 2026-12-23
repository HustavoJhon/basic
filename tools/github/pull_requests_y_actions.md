# Pull requests y GitHub Actions

## 1. Pull request, paso a paso

Un pull request (PR) propone unir tu rama con otra y permite revisarla antes.

1. Sube tu rama: `git push -u origin feat/buscador`.
2. Abre el PR en la web, o con `gh pr create`.
3. Explica **qué** cambia, **por qué** y **cómo probarlo**.
4. Atiende los comentarios con commits nuevos en la misma rama.
5. Fusiónalo cuando esté aprobado y pasen las pruebas.

Escribe `Closes #12` en la descripción y el issue 12 se cerrará al fusionar en la
rama principal.

## 2. Tres formas de fusionar

| Opción | Resultado |
|---|---|
| Merge commit | Conserva todos los commits y añade uno de unión |
| Squash and merge | Une todo en un solo commit |
| Rebase and merge | Añade los commits uno a uno, en línea |

## 3. Contribuir a un proyecto ajeno

1. Haz un **fork**: una copia en tu cuenta.
2. Clónalo, crea una rama y sube los cambios.
3. Abre un PR hacia el repositorio original.

Lee antes su `CONTRIBUTING.md`, si lo tiene.

## 4. GitHub Actions

Ejecuta tareas cuando ocurre algo en el repositorio. Se configura en
`.github/workflows/`.

```yaml
name: CI
on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

jobs:
  pruebas:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 22
          cache: npm
      - run: npm ci
      - run: npm test
```

| Término | Significado |
|---|---|
| Workflow | El archivo completo |
| Evento (`on`) | Lo que lo dispara |
| Job | Grupo de pasos en una misma máquina |
| Step | Un comando o una acción ya hecha |

Este repositorio tiene un ejemplo real: [ci.yml](../../.github/workflows/ci.yml).

## 5. Secretos

Guarda las claves en *Settings → Secrets and variables → Actions* y úsalas como
`${{ secrets.MI_CLAVE }}`. Nunca las escribas en el archivo.

## 6. Un buen README responde a

1. ¿Qué es y para quién?
2. ¿Cómo lo instalo?
3. ¿Cómo lo uso? Con un ejemplo que se pueda copiar.
4. ¿Con qué licencia?
