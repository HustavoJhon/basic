# Configuración de Git

## Instalación

Descarga Git desde https://git-scm.com/ e instálalo para tu sistema.

## Niveles de configuración

- `--system`: aplica a todo el sistema.
- `--global`: aplica a tu usuario.
- `--local`: aplica solo al repositorio actual (tiene prioridad).

```bash
# Identidad
git config --global user.name "username"
git config --global user.email "username@gmail.com"

# Ver configuración
git config --list
git config --global --list
git config --local --list

# Editor por defecto
git config --global core.editor "code --wait"  # VS Code
git config --global core.editor "nvim"          # Neovim

# Colores
git config --global color.ui auto

# Saltos de línea (CRLF)
git config --global core.autocrlf true   # Windows
git config --global core.autocrlf input  # Linux/macOS
```
