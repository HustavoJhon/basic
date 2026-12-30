# GitHub Actions

GitHub ejecuta tareas cuando pasa algo en el repositorio: un `push`, un pull request, una hora
del día. Lo habitual es comprobar cada cambio (**integración continua**) y publicar.

## Vocabulario

```text
Workflow   un archivo en .github/workflows/
 └─ Job    una máquina limpia; varios van en paralelo
     └─ Step   una orden (run) o una acción hecha por otros (uses)
```

## Un workflow completo

```yaml
name: Comprobar

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

jobs:
  pruebas:
    runs-on: ubuntu-latest
    timeout-minutes: 10
    strategy:
      matrix:
        node: [22, 24]
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: ${{ matrix.node }}
          cache: npm
      - run: npm ci
      - run: npm test
```

- **`matrix`** repite el trabajo con cada versión.
- **`permissions`** limita el token automático: por defecto, solo leer.
- **`concurrency`** cancela la ejecución anterior si subes otro cambio.
- **`timeout-minutes`** evita que algo colgado gaste horas.

## Encadenar trabajos

```yaml
  publicar:
    needs: pruebas
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    environment: produccion
    steps:
      - uses: actions/checkout@v4
      - run: ./publicar.sh
        env:
          TOKEN: ${{ secrets.TOKEN_PUBLICAR }}
```

`needs` espera a que las pruebas pasen. Cada job empieza en una máquina vacía: para pasar
archivos entre ellos se usan `upload-artifact` y `download-artifact`.

## Secretos

Se guardan en *Settings → Secrets and variables* y se leen con `secrets.NOMBRE`. GitHub los tapa
en los registros. Los pull requests que llegan desde un *fork* no los reciben.

## Que sea obligatorio

En las reglas de la rama `main`, exige que «pruebas» termine bien antes de fusionar. Sin eso, el
workflow solo informa.

## Cuando falla

1. Abre el paso en rojo y lee desde **el primer** error.
2. Repite la misma orden en tu equipo.
3. Si solo falla allí, suele ser una versión distinta, un archivo que no subiste o las mayúsculas
   de un nombre: Linux distingue `Datos.txt` de `datos.txt`.

`gh run watch` sigue una ejecución y `gh run view --log-failed` enseña solo lo que falló.

## Errores comunes

- **Meter datos ajenos en `run`.** `run: echo "${{ github.event.pull_request.title }}"` ejecuta lo
  que alguien escriba en el título. Pásalo por `env` y usa `"$TITULO"`.
- Usar acciones de desconocidos con una etiqueta que pueden mover. Fíjalas a un commit.
- `pull_request_target` con el código del pull request: da tus secretos a cualquiera.

Sigue con [investigar el historial](../git/buscar.md).
