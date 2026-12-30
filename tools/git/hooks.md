# Hooks: automatizar en tu equipo

Un **hook** es un programa que Git ejecuta en un momento concreto. Si termina con un código
distinto de cero, los de tipo `pre-` detienen la operación.

| Hook | Cuándo | Para |
|---|---|---|
| `pre-commit` | antes de crear el commit | formato, buscar secretos |
| `commit-msg` | al escribir el mensaje | comprobar su formato |
| `pre-push` | antes de subir | pasar las pruebas |
| `post-merge` | después de un `pull` | instalar dependencias nuevas |

## Uno que rechaza secretos

```bash
git init -q -b main practica && cd practica
mkdir .githooks
cat > .githooks/pre-commit <<'FIN'
#!/bin/sh
if git diff --staged -U0 | grep -E '^\+.*(password|api_key) *= *.+' ; then
  echo "Parece un secreto. Commit cancelado."
  exit 1
fi
FIN
cat > .githooks/commit-msg <<'FIN'
#!/bin/sh
asunto=$(head -n 1 "$1")
if [ ${#asunto} -gt 72 ]; then
  echo "El asunto tiene ${#asunto} caracteres; el máximo es 72."
  exit 1
fi
FIN
chmod +x .githooks/*
git config core.hooksPath .githooks

echo "password = 1234" > config.txt
git add config.txt
git commit -m "Añade la configuración" || echo "no se ha creado"
```

```text
+password = 1234
Parece un secreto. Commit cancelado.
no se ha creado
```

```bash
echo "usar_cache = si" > config.txt
git add . && git commit -qm "Añade la configuración" && git log --oneline
```

## Compartirlos

Los de `.git/hooks` no se suben al repositorio. Por eso se guardan en una carpeta normal,
`.githooks`, y cada persona activa `core.hooksPath` una vez. Herramientas como `pre-commit`,
`lefthook` o `husky` lo resuelven y solo revisan los archivos que cambiaron.

## Rápidos o nadie los usará

`git commit --no-verify` se los salta. Si `pre-commit` tarda un minuto, todos lo escribirán. Lo
lento (pruebas completas) va en `pre-push` o, mejor, en [GitHub Actions](../github/actions.md).

## Error común

Tomarlos como una garantía. Se ejecutan en el equipo de cada uno y se pueden desactivar: son una
ayuda para enterarse antes. La comprobación que manda es la del servidor.
