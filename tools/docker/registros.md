# Publicar imágenes

Un **registro** guarda imágenes para que otras máquinas las descarguen: Docker Hub, GitHub
(`ghcr.io`) o uno propio.

## El nombre dice adónde va

```text
ghcr.io / ada / tienda : 1.4.2
registro  dueño  imagen  etiqueta
```

Sin registro se entiende Docker Hub: `nginx` es `docker.io/library/nginx:latest`.

```bash
docker tag alpine:latest ghcr.io/ada/base:1.0.0
docker images ghcr.io/ada/base
docker rmi ghcr.io/ada/base:1.0.0
```

`tag` no copia nada: es otro nombre para la misma imagen.

```text
docker login ghcr.io
docker push ghcr.io/ada/tienda:1.4.2
```

## Las etiquetas se mueven

`postgres:18` hoy no es la misma imagen que dentro de un mes. `latest` ni siquiera significa la más
nueva: es solo el nombre por defecto.

| Referencia | Cambia | Para |
|---|---|---|
| `app:latest` | siempre | probar algo rápido |
| `app:18` | con los parches | desarrollo |
| `app:1.4.2` | no debería | despliegues |
| `app@sha256:…` | nunca | reproducir exactamente lo mismo |

Una buena costumbre es etiquetar también con el commit: `app:git-3f2a9c1` dice qué código lleva.

## Desde GitHub Actions

```yaml
name: Publicar
on:
  push:
    tags: ["v*"]
permissions:
  contents: read
  packages: write
jobs:
  imagen:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: docker/setup-qemu-action@v3
      - uses: docker/setup-buildx-action@v3
      - uses: docker/login-action@v3
        with:
          registry: ghcr.io
          username: ${{ github.actor }}
          password: ${{ secrets.GITHUB_TOKEN }}
      - uses: docker/build-push-action@v6
        with:
          push: true
          platforms: linux/amd64,linux/arm64
          tags: ghcr.io/${{ github.repository }}:${{ github.ref_name }}
          cache-from: type=gha
          cache-to: type=gha,mode=max
```

## Varias arquitecturas

Una imagen hecha en un Mac con chip M (`arm64`) no arranca en un servidor `amd64`: `exec format
error`. `platforms` construye las dos bajo el mismo nombre y cada máquina baja la suya.

## Error común

Construir otra vez en producción. Se construye **una vez**, se prueba esa imagen y se despliega esa
misma. Si se reconstruye, puede traer versiones distintas de las que probaste.

Sigue con la [orquestación](orquestacion.md).
