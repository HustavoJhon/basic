# Hashes, firmas y cifrado

Tres herramientas distintas que se confunden a menudo:

| | Responde a | ¿Se puede deshacer? |
|---|---|---|
| **Hash** | ¿Ha cambiado este archivo? | No |
| **Cifrado** | ¿Quién puede leerlo? | Sí, con la clave |
| **Firma** | ¿Quién lo ha hecho? | No: se comprueba |

## Hash

```console
$ echo hola > a.txt
$ sha256sum a.txt
133ee989293f92736301280c6f14c89d521200c17dcdcecca30cd20705332d44  a.txt
$ sha256sum a.txt > a.sha256
$ sha256sum -c a.sha256
a.txt: OK
$ echo Hola > a.txt
$ sha256sum -c a.sha256
a.txt: FAILED
sha256sum: WARNING: 1 computed checksum did NOT match
```

Cambiar una letra cambia todo el resultado. Así se comprueba que una descarga ha llegado completa.
MD5 y SHA-1 ya no sirven frente a alguien malintencionado.

Ojo: si el hash está en la misma web que el archivo, quien cambie uno puede cambiar el otro. Para
eso está la **firma**.

## Cifrar un archivo

```console
$ echo "dato privado" > secreto.txt
$ gpg -q --batch --passphrase demo -c secreto.txt
$ file -b secreto.txt.gpg | cut -d' ' -f1-4
PGP symmetric key encrypted
$ gpg -q --batch --passphrase demo -d secreto.txt.gpg
dato privado
```

En la práctica se escribe `gpg -c secreto.txt` y pide la contraseña: escrita en el comando
quedaría en el historial.

`-c` usa una **misma contraseña** para cifrar y descifrar. Con un **par de claves**, cualquiera
cifra con la pública y solo abre quien tiene la privada.

## Firmas

```bash
gpg --verify programa.tar.gz.sig programa.tar.gz
```

`Good signature` solo dice que la hizo esa clave. Que la clave sea de quien dice ser lo compruebas
tú, con su huella.

## Certificados

HTTPS usa las dos cosas: un certificado firmado que identifica la web y tráfico cifrado.

```bash
openssl s_client -connect example.com:443 -servername example.com < /dev/null 2>/dev/null |
    openssl x509 -noout -subject -enddate
```

## El disco entero

Con **LUKS**, sin la contraseña un disco robado no se puede leer. Se activa al instalar el
sistema. Protege el equipo apagado, no mientras lo usas.

```bash
sudo cryptsetup luksDump /dev/nvme0n1p2
sudo cryptsetup luksHeaderBackup /dev/nvme0n1p2 --header-backup-file cabecera.img
```

Guarda esa copia de la cabecera fuera del equipo: si se daña, los datos se pierden.

## Contraseñas y secretos

```bash
openssl rand -base64 24
```

- Usa un gestor de contraseñas y una distinta en cada sitio.
- No las pases como argumento: se ven en `ps` y en el historial.
- No las guardes en Git. Si alguna llega a subirse, **cámbiala**: borrarla del historial no basta.

Sigue con [Qué es un contenedor por dentro](contenedores.md).
