# Bucles

## `for`

```console
$ for color in rojo verde; do echo "$color"; done
rojo
verde
$ for i in {1..3}; do echo "vuelta $i"; done
vuelta 1
vuelta 2
vuelta 3
$ for (( i = 0; i < 6; i += 2 )); do echo "$i"; done
0
2
4
```

Con una variable no valen las llaves: `{1..$n}` no funciona. Usa `for (( … ))` o `seq "$n"`.

## Archivos

Usa el comodín directamente, nunca `$(ls)`, que se rompe con los espacios:

```bash
#!/usr/bin/env bash
for foto in fotos/*.jpg; do
    [[ -e $foto ]] || continue
    echo "→ $foto"
done
```

```console
$ ./listar.sh
→ fotos/a.jpg
→ fotos/b c.jpg
```

La línea de `continue` cubre el caso de que no haya ninguna: el patrón se quedaría tal cual, como
`fotos/*.jpg`.

## Leer línea a línea

```bash
#!/usr/bin/env bash
while read -r nombre edad; do
    echo "$nombre tiene $edad"
done < personas.txt
```

```console
$ ./leer.sh
ana tiene 30
leo tiene 41
$ while IFS=, read -r a b; do echo "$b-$a"; done <<< "uno,dos"
dos-uno
```

`IFS=,` cambia el separador solo para ese `read`. Para leer la línea **entera** sin perder
espacios, `while IFS= read -r linea`.

## La trampa de la tubería

```console
$ total=0
$ cat personas.txt | while read -r _ edad; do (( total += edad )); done
$ echo $total
0
$ while read -r _ edad; do (( total += edad )); done < personas.txt
$ echo $total
71
```

Cada parte de una tubería se ejecuta en **otra** shell: sus variables se pierden. Redirige la
entrada con `<`, o con `< <(comando)` si viene de un comando.

## `while`, `until` y salir

```console
$ n=3; while (( n > 0 )); do echo $n; (( n-- )); done
3
2
1
$ for i in 1 2 3 4; do (( i == 2 )) && continue; (( i == 4 )) && break; echo $i; done
1
3
```

Un patrón útil es reintentar:

```bash
until curl -fs http://localhost:8080/salud; do
    sleep 2
done
```

Sigue con [Argumentos y funciones](funciones.md).
