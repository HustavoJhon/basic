# Tu primer script

Un script es un archivo con comandos. Se escribe una vez y se repite siempre igual.

```bash
#!/usr/bin/env bash
# Saluda y dice cuántos archivos hay aquí.

nombre="Ana"
total=$(ls | wc -l)
echo "Hola, $nombre. Hay $total archivos."
```

```console
$ chmod +x saludo.sh
$ ./saludo.sh
Hola, Ana. Hay 3 archivos.
```

- La primera línea, `#!`, indica con qué programa se ejecuta.
- `chmod +x` lo hace ejecutable, una sola vez.
- `./` es necesario: la shell solo busca programas en los directorios de `PATH`.

## Variables

```console
$ ciudad="La Paz"
$ echo "Vivo en $ciudad"
Vivo en La Paz
$ echo "Archivo: ${ciudad}_2024"
Archivo: La Paz_2024
$ precio = 5
bash: precio: command not found
```

Sin espacios alrededor de `=`: con ellos, Bash cree que `precio` es un programa. Las llaves
separan el nombre de lo que sigue.

Guarda la salida de un comando con `$(…)`:

```console
$ hoy=$(date -d 2024-05-17 +%F)
$ echo "copia-$hoy.tar.gz"
copia-2024-05-17.tar.gz
```

## Cuentas

`$(( ))` calcula con **enteros**:

```console
$ a=7; b=2
$ echo $((a + b)) $((a / b)) $((a % b)) $((a ** b))
9 3 1 49
$ awk "BEGIN { print $a / $b }"
3.5
```

Para decimales se recurre a `awk`.

## Leer del usuario

```bash
#!/usr/bin/env bash
read -r -p "¿Cuántos años tienes? " edad
echo "El año que viene tendrás $((edad + 1))"
```

```console
$ echo 30 | ./edad.sh
El año que viene tendrás 31
```

`-r` evita que `\` se interprete. Con `-s` no se ve lo que se escribe: para contraseñas.

## Variables de entorno

Las heredan los programas que lanzas solo si se exportan:

```console
$ color=azul
$ bash -c 'echo "color: $color"'
color: 
$ export color
$ bash -c 'echo "color: $color"'
color: azul
$ color=rojo bash -c 'echo "color: $color"'
color: rojo
```

| Variable | Contiene |
|---|---|
| `HOME`, `USER` | Tu directorio y tu nombre |
| `PATH` | Dónde se buscan los programas |
| `EDITOR` | Tu editor preferido |

Para que un cambio sea permanente, escríbelo en `~/.bashrc`, que se lee al abrir una terminal, y
aplícalo con `source ~/.bashrc`.

Sigue con [Condiciones](condiciones.md).
