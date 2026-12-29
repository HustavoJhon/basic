# Permisos de archivos

```console
$ ls -l
total 8
-rw-r--r-- 1 ana ana 26 May 17  2024 copia.sh
drwxr-xr-x 2 ana ana 40 May 17  2024 fotos
-rw-r--r-- 1 ana ana  2 May 17  2024 notas.txt
```

El primer carácter es el tipo: `-` archivo, `d` directorio, `l` enlace. Después van tres grupos de
tres: **dueño**, **grupo** y **otros**.

| Letra | Número | En un archivo | En un directorio |
|---|---|---|---|
| `r` | 4 | Leerlo | Ver los nombres que contiene |
| `w` | 2 | Modificarlo | Crear, renombrar y borrar dentro |
| `x` | 1 | Ejecutarlo | Entrar y acceder a su contenido |

Borrar un archivo depende del permiso `w` del **directorio**, no del archivo.

## Cambiarlos

Con números, sumando los de cada grupo: `rwx` es 7, `rw-` es 6, `r-x` es 5, `r--` es 4.

```console
$ chmod 640 notas.txt
$ stat -c '%a %A %n' notas.txt
640 -rw-r----- notas.txt
$ chmod u+x copia.sh
$ stat -c '%a %A %n' copia.sh
744 -rwxr--r-- copia.sh
$ ./copia.sh
copiando
```

Con letras: `u` dueño, `g` grupo, `o` otros, `a` todos; `+` añade, `-` quita y `=` fija.
`chmod g-w,o= archivo` quita la escritura al grupo y todo a los demás.

| Uso | Permiso |
|---|---|
| Archivo normal | 644 |
| Archivo privado, como una clave SSH | 600 |
| Script o directorio | 755 |
| Directorio privado | 700 |

## Solo se mira un grupo

Si eres el dueño, cuentan los permisos del dueño, aunque los del grupo sean más amplios:

```console
$ chmod 044 notas.txt
$ cat notas.txt
cat: notas.txt: Permission denied
$ chmod 644 notas.txt
```

## Todo un directorio

`chmod -R 755` hace ejecutables también los archivos normales. `X`, en mayúscula, pone `x` solo a
los directorios y a lo que ya era ejecutable:

```console
$ chmod -R u=rwX,go=rX .
$ stat -c '%a %n' *
755 copia.sh
755 fotos
644 notas.txt
```

## Cambiar de dueño

```bash
sudo chown ana:devs informe.txt
sudo chown -R www-data: /srv/web
```

## `Permission denied`

1. `ls -l archivo`: ¿qué permisos tiene y de quién es?
2. `id`: ¿eres el dueño o estás en el grupo?
3. `namei -l /ruta/al/archivo`: muestra **cada** directorio del camino. A todos les hace falta
   `x`.

`chmod 777` nunca es la respuesta: cualquiera podría modificarlo.

Sigue con [Permisos especiales](permisos_especiales.md).
