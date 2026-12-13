---
title: Lo que pidieron los usuarios desde 0.1.2 y lo que hicimos
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: Desde 0.1.2 pidieron fuentes, texto más nítido, zoom y VNC. Esto está en main para 0.1.3, en curso, planeado y sin probar.
source: 1c1e1c1ff400
---

[0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) salió el 12 de diciembre. Desde entonces siguieron escribiendo en GitHub y en Habr. Gracias. Así está cada petición el 13 de diciembre de 2026. **0.1.3 aún no está publicada.** Todo lo de «Novedades» está solo en `main`.

## Novedades

- **Fuente, tamaño y colores del terminal** ([#225](https://github.com/adramelech/MyXterm/issues/225), parte de fuentes de [#212](https://github.com/adramelech/MyXterm/issues/212), [PR #276](https://github.com/adramelech/MyXterm/pull/276)). Ajustes > Terminal tiene un selector de fuente, un tamaño de fuente por defecto y un esquema de colores que ya no sigue el tema de la app: Automático, Night, Day, Night HC y dos nuevos, Slate y Sand.
- **Zoom con Ctrl y la rueda del ratón** ([#278](https://github.com/adramelech/MyXterm/issues/278), [PR #283](https://github.com/adramelech/MyXterm/pull/283)) en todos los sistemas.
- **La búsqueda de actualizaciones está activada por defecto** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). Los metadatos van firmados, nada le identifica y se puede desactivar. Una actualización nunca reinicia la app con sesiones activas.
- **VNC en una pestaña de MyXterm, también a través de un túnel SSH** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). Aún faltan el portapapeles y la contraseña guardada para VNC.

## Corregido

- **Texto más nítido en Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277), [PR #283](https://github.com/adramelech/MyXterm/pull/283)). Con el suavizado de fuentes desactivado, el texto se veía borroso. Ahora se dibuja sin desenfoque, y las celdas del terminal caen en píxeles enteros en todos los sistemas. También solo en `main`.

## En curso

Las correcciones están escritas; los pull requests están abiertos y se están probando.

- La ventana no se podía mover con la barra de comandos oculta ([PR #284](https://github.com/adramelech/MyXterm/pull/284), informado en Habr).
- En Windows 10 1809 la ventana no se podía arrastrar y perdía el foco ([#287](https://github.com/adramelech/MyXterm/issues/287), [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- Seleccionar texto más largo que una pantalla y ampliar la selección con Mayús+clic ([#275](https://github.com/adramelech/MyXterm/issues/275), [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- Nombres de usuario SSH con arroba, como `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- Files recuerda la vista de lista o cuadrícula, y el panel SFTP deja de abrirse cada vez ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- Un ajuste para que Ctrl+RePág y Ctrl+AvPág lleguen a vim en lugar de cambiar de pestaña ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## Planeado

Aún sin fechas. Vea la [hoja de ruta](/roadmap).

- Pasos de inicio tras entrar por SSH: convertirse en root con `su -` o `sudo -i`, con la contraseña del llavero del sistema y nunca en el archivo de sesiones ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- Keep-alive de RDP para que el equipo remoto no se bloquee por inactividad ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- Editar un archivo remoto desde el panel Files con un editor externo ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- Abrir una conexión en una pestaña nueva con clic central ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- Una paleta ANSI ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- Orden manual de las sesiones ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- Una opción para omitir la confirmación al cerrar ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- Mostrar el contenido del portapapeles antes de pegar varias líneas ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- Arrastrar una pestaña sobre la actual para ver ambas lado a lado, como en Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- Registrar todos los comandos ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- Reasignación completa de teclas en Ajustes ([#201](https://github.com/adramelech/MyXterm/issues/201)).

Las apps para iOS y Android llegarán cuando la app de escritorio sea estable y completa.

## Esperamos su respuesta

Tres correcciones de 0.1.2 necesitan la respuesta de quienes las comunicaron: inicio de sesión SSH con contraseña ([#208](https://github.com/adramelech/MyXterm/issues/208)), bloqueos del puerto COM ([#217](https://github.com/adramelech/MyXterm/issues/217)) y la ventana en pantallas pequeñas ([#221](https://github.com/adramelech/MyXterm/issues/221)). ¿Ya funciona con 0.1.2? Basta un comentario breve en el issue.

## Aún sin probar

La mayoría de los puntos de 0.1.3 solo tienen pruebas automáticas. Antes de la versión probamos a mano en Windows y Linux. Hasta entonces, considérelos sin probar.

## Escríbanos

¿Algo falla o falta? [Abra un issue](https://github.com/adramelech/MyXterm/issues) o inicie una [discusión en GitHub](https://github.com/adramelech/MyXterm/discussions). Solemos corregirlo en horas o pocos días.
