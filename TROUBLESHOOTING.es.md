# StreamPhone: cuando algo no funciona

[English](TROUBLESHOOTING.md) · [Čeština](TROUBLESHOOTING.cs.md) · [Slovenčina](TROUBLESHOOTING.sk.md) · [Deutsch](TROUBLESHOOTING.de.md) · [Polski](TROUBLESHOOTING.pl.md) · **Español** · [Français](TROUBLESHOOTING.fr.md)

Busca tu problema abajo y prueba los pasos uno a uno; los dos primeros resuelven la mayoría. Si nada ayuda, rellena el informe del final (o la hoja de `StreamPhone-problem-report.xlsx`) y envíalo.

## Primero, comprueba rápido

- [ ] StreamPhone está en marcha en el ordenador (su icono está en el área de notificaciones o en la barra de menús).
- [ ] El teléfono y el ordenador están conectados al mismo router, y el teléfono no está en una Wi-Fi de invitados.
- [ ] En la app del ordenador, pestaña **Conexión**, está activado **Permitir Wi-Fi**.
- [ ] Tienes la última versión en el ordenador y en el teléfono ([versiones](https://github.com/opdev-271/StreamPhone/releases)).
- [ ] Cerrar y volver a abrir StreamPhone en ambos dispositivos no ayudó.

## Problemas frecuentes

### 1. El teléfono no encuentra el ordenador

1. Repasa la comprobación rápida de arriba, sobre todo la Wi-Fi de invitados: esas redes separan los dispositivos a propósito.
2. Si la pestaña **Conexión** dice que el firewall de Windows puede estar bloqueando el teléfono, haz clic en **Permitir en el firewall** y confirma.
3. Si el ordenador está en varias redes (cable y Wi-Fi, VPN, máquinas virtuales), elige otra dirección en **Red del ordenador**; debe empezar igual que la dirección del teléfono.
4. Android 17 y posteriores: la app debe poder buscar dispositivos cercanos (Ajustes → Aplicaciones → StreamPhone → Permisos).
5. Mac: permite a StreamPhone buscar dispositivos en redes locales (Ajustes del Sistema → Privacidad y seguridad → Red local).
6. ¿Nada aún? En la app del teléfono toca **Escribir dirección** y copia la dirección y el código de la pestaña **Conexión**.

### 2. Windows no instala o no abre StreamPhone

1. «Windows protegió su PC»: haz clic en **Más información** → **Ejecutar de todas formas**.
2. «El Control inteligente de aplicaciones bloqueó una aplicación»: StreamPhone aún no está firmado. Mira *Smart App Control* en el README: espera a una versión firmada, prueba una versión anterior o (con cuidado) desactiva Smart App Control.
3. También puede pararlo un antivirus; permite StreamPhone en él.

### 3. El código de emparejamiento no funciona

1. Un código sirve una vez y durante 10 minutos. Haz clic en **Código nuevo** en la pestaña **Conexión** y usa el nuevo.
2. Tras ocho intentos fallidos el código se cambia; usa el nuevo que muestra el ordenador.
3. Escríbelo tal cual; no importan mayúsculas o minúsculas.

### 4. En el ordenador no aparece la pregunta cuando el teléfono quiere conectarse

1. Puede estar detrás de otras ventanas; mira la barra de tareas o el Dock.
2. Solo se muestra una pregunta a la vez. Tras **No**, el mismo teléfono debe esperar un minuto antes de volver a preguntar.
3. En un Mac la pregunta se cierra sola como un no a los 90 segundos.

### 5. El teléfono se conecta pero los botones no hacen nada

1. Un botón que abre un programa necesita la ruta correcta en tu ordenador; cámbiala en la pestaña **Botones**.
2. Los atajos de teclado van a la ventana en primer plano; haz clic primero en el programa.
3. Algunos programas que se ejecutan como administrador ignoran las teclas de un programa normal.
4. Mac: permite StreamPhone en Ajustes del Sistema → Privacidad y seguridad → **Accesibilidad**, y **Automatización** para Spotify y Música.

### 6. La conexión por cable no funciona

1. Activa la **Depuración USB** en el teléfono (Opciones de desarrollador) y confirma «Permitir depuración USB» al conectarlo.
2. El ordenador necesita `adb` (Android platform-tools); pon `adb.exe` y sus dos bibliotecas en la carpeta donde se instaló StreamPhone.
3. Prueba otro cable o puerto: algunos cables solo cargan.
4. El Wi-Fi no necesita nada de esto y es la vía recomendada.

### 7. El widget del reproductor no muestra nada

1. Windows: el reproductor debe informar a los controles multimedia de Windows (Spotify, los navegadores y la mayoría de reproductores lo hacen).
2. Mac: solo se admiten Spotify y Música.
3. Pon algo a sonar primero; el widget solo muestra lo que suena o está en pausa.

### 8. La pantalla del teléfono se apaga

1. La app de Android mantiene la pantalla encendida por sí sola.
2. En un navegador, toca la página una vez tras cargarla; si aún se apaga, activa *Opciones de desarrollador → Pantalla activa* (Android) o pon *Bloqueo automático → Nunca* (iPhone).

### 9. Discord no muestra a nadie o no a mis amigos

1. Discord no da a las apps tu lista de amigos; StreamPhone solo ve a la gente de los servidores donde está tu propio bot, o de servidores con el widget activado.
2. Estado del bot «Faltan intents»: activa *Presence Intent* y *Server Members Intent* en el Developer Portal.
3. Estado del bot «Discord rechazó el token»: pega un token nuevo (Reset Token).
4. Escribe los nombres de tus amigos como los muestra Discord.

### 10. La app del teléfono se cierra sola

1. Ábrela de nuevo: una línea abajo dice por qué se cerró. Tócala para copiar los detalles y pégalos en el informe.

### 11. La actualización falla

1. Descarga el instalador de la página de la versión y ejecútalo tú.
2. Si Windows bloquea la nueva versión (Smart App Control), sigue usando la que tienes.

### 12. Idioma incorrecto

1. En la app del ordenador elige el idioma arriba, junto al nombre. **Según el dispositivo** usa el idioma de cada dispositivo.

## Informe

Cópialo, rellénalo y envíalo. Las capturas de pantalla ayudan mucho.

```
Versión de StreamPhone en el ordenador: (pestaña Conexión → Actualizaciones → Versión instalada)
Versión de StreamPhone en el teléfono: (Android: Ajustes → Aplicaciones → StreamPhone)
Ordenador: (Windows 10/11 o macOS, y su versión)
Teléfono: (modelo y versión de Android, o iPhone)
Conexión: (Wi-Fi / cable / navegador)
Problema de la lista de arriba: 
Qué hiciste: (paso a paso)
Qué pasó: (mensajes de error exactos)
Qué esperabas: 
Detalles del cierre en el teléfono: (si la app se cerró sola)
```

## Dónde enviarlo

Con el formulario al final de la página de StreamPhone: https://opdev.pages.dev/p/streamphone. Pega el informe en el mensaje (o adjunta la hoja rellenada) y añade las capturas; una captura también se puede pegar directamente en el mensaje.

O abre una nueva incidencia (issue) en GitHub: https://github.com/opdev-271/StreamPhone/issues (adjunta las capturas y la hoja rellenada).
