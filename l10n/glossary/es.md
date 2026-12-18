# Spanish (es) app glossary

Status: machine draft, researched against public Spanish UIs. Not reviewed by a native speaker (see `es-open-questions.md`). Target: neutral Spanish readable in Spain and Latin America (the website glossary `website/i18n/glossary.es.md` makes the same choice).

## Conventions

- **Register:** formal "usted", never "tú"/"vos"/"ustedes". Labels, buttons and menu items use the bare infinitive or a noun ("Cambiar nombre", "Nueva pestaña"); sentences that address the reader use the usted-imperative ("Elija…", "Pulse…", "Compare…"); neutral or impersonal wording is preferred where it stays short. Source: Microsoft Spanish (Neutral) style guide allows "tú" for consumer products but uses "usted" for Cloud, Enterprise, developer and server products; Windows Terminal, VS Code, Konsole, GNOME Terminal, Remmina, FileZilla and Microsoft Learn (OpenSSH, RDP pages) all use "usted"/impersonal. The website glossary prefers impersonal; the app keeps usted-imperative for instructions, which is compatible.
- **Quotes:** «…» for quoted names and UI labels, “…” only for a quote inside «…». No ASCII `"`, no English “…” at the outer level.
- **Ellipsis:** one character "…", no space before it ("Configuración…").
- **Dash:** the draft uses a colon or comma where the English has an em dash; no spaced em dash is added.
- **Numbers:** decimal comma, thousands separated by a thin or no-break space or a dot; "{pct} %" keeps a space before %. No inverted-comma reformatting of placeholders.
- **Capitalization:** sentence case for buttons, menu items, titles and settings ("Nueva pestaña", not "Nueva Pestaña"); only the first word and proper nouns are capitalized. Month and weekday abbreviations lower case ("ene", "feb", "sept"). Accents on capitals are kept ("Áreas").
- **Punctuation:** inverted ¿…? and ¡…! always paired; "p. ej." (no comma after it); "etc." Spaces around "·" separators are kept as in the source.
- **Compounds and loanwords:** established loanwords stay (host, shell, prompt, router, switch, firewall, script, canary, log only as "registro"); no hyphen compounds invented.
- **Key names stay English** exactly as printed in the app (`Ctrl`, `Shift`, `Alt`, `Enter`, `Delete`, `Esc`, `Tab`, `Insert`, `PgUp`/`PgDn`, `Caps Lock`), the same as the website glossary. Spelled out in Spanish only for "Espacio" (open question). Microsoft's guide prefers "Entrar/Retroceso/Supr" for Spanish keyboards, but the printed key legend in the app is English, so the hints must match.
- **Never translated:** MyXterm, SSH, SFTP, SCP, RDP, VNC, Telnet, Mosh, SOCKS, ProxyJump, OpenSSH, PuTTY, MobaXterm, SecureCRT, TigerVNC, RealVNC, TightVNC, UltraVNC, FreeRDP, Windows App, 1Password, Bitwarden, KeePassXC, Homebrew, MacPorts, Flatpak, AppImage, known_hosts, authorized_keys, PEM, TLS, NLA, SHA-1/SHA-256, ANSI, ZMODEM, PROD / STG / LAB plates, keyboard-interactive, and every `{placeholder}`, `\n`, file name and command line. Consistent with the "Never translated" section of the website glossary.

## Sources

Only pages that were actually opened (plain text, .po, .resw, .json, HTML or PDF read as text):

- **MS-Style** = Microsoft Spanish (Neutral) Style Guide, https://aka.ms/spanish-neutral-styleguide (front matter, tú/usted, capitalization, punctuation, verbs, keyboard keys). The Spain guide PDF was downloaded but not read.
- **WT** = Windows Terminal es-ES `Resources.resw` and the en-US counterparts, `https://raw.githubusercontent.com/microsoft/terminal/main/src/cascadia/{TerminalApp,TerminalConnection,TerminalControl,TerminalSettingsEditor,TerminalSettingsModel,UIHelpers,CascadiaPackage}/Resources/es-ES/Resources.resw`.
- **VSC** = VS Code Spanish language pack, https://raw.githubusercontent.com/microsoft/vscode-loc/main/i18n/vscode-language-pack-es/translations/main.i18n.json
- **Konsole** = https://invent.kde.org/utilities/konsole/-/raw/master/po/es/konsole.po
- **GNOME-T** = GNOME Terminal, https://gitlab.gnome.org/GNOME/gnome-terminal/-/raw/master/po/es.po
- **Remmina** = https://gitlab.com/Remmina/Remmina/-/raw/master/po/es.po
- **FileZilla** = https://sources.debian.org/data/main/f/filezilla/3.72.1-1/locales/es.po
- **MS-Learn** = https://learn.microsoft.com/es-es/windows-server/administration/openssh/openssh_keymanagement , .../openssh_overview , .../openssh_server_configuration , https://learn.microsoft.com/es-es/azure/virtual-desktop/users/connect-remote-desktop-client , https://learn.microsoft.com/es-es/windows-server/remote/remote-desktop-services/clients/remote-desktop-allow-access , https://learn.microsoft.com/es-es/azure/devops/pipelines/process/deployment-jobs
- **K8s** = https://kubernetes.io/es/docs/concepts/workloads/controllers/deployment/ (canary)
- **Bitwarden** = https://bitwarden.com/es-la/help/ ("bóveda"); **1Password** = https://1password.com/es and https://support.1password.com/es (fetched, inconclusive); **KeePassXC** = https://keepassxc.org user guide (fetched, no matches).
- **Website** = `website/i18n/glossary.es.md` in this repository.
- **Not read:** WinSCP (only distributed as a zip/DLL, skipped on instruction), Apple support pages, the Microsoft Spain style guide PDF.

## Terms

| English | Chosen | Rejected | Sources | Note |
|---|---|---|---|---|
| session | sesión | | WT, VSC, Konsole, Remmina, FileZilla | Compounds: sesión SSH, sesión PROD, sesiones guardadas, sesión remota. |
| saved session | sesión guardada | | WT "perfil"; Remmina | |
| tab | pestaña | ficha, solapa, tab | WT, VSC, Konsole, GNOME-T, FileZilla | Website glossary agrees. |
| cold tab | pestaña en frío | pestaña inactiva | none (MyXterm term) | A tab restored but not yet connected. Open question. |
| pane | panel | subventana, panel dividido | WT "panel" | Website agrees. |
| split right / down | dividir a la derecha / hacia abajo | | WT, Konsole "Dividir vista" | Short form kept in menus. |
| sidebar | barra lateral | panel lateral | VSC "barra lateral" | |
| workspace | espacio de trabajo | área de trabajo | VSC "espacio de trabajo"; WT "área de trabajo" | VS Code wording chosen: closer to the file-based meaning. |
| window | ventana | | WT, GNOME-T | |
| terminal | terminal (m.) | la terminal | VSC, WT, Konsole "el terminal"; GNOME-T "la terminal" | Masculine, as in Spain; understood in Latin America. Open question. |
| shell | shell | intérprete de comandos, consola | VSC "shell"; Konsole/GNOME-T "intérprete" | Loanword is shorter and what network engineers say. |
| prompt (shell prompt) | prompt | indicador, símbolo del sistema | GNOME-T keywords "prompt" | Shell prompt only. |
| password / sign-in request | solicitud de contraseña | aviso, prompt de contraseña | Remmina, VSC "solicitud" | A password dialog or ssh question is a "solicitud", never "prompt". |
| notice | aviso | notificación | WT, VSC | Informational messages only. |
| command | comando | orden | VSC, WT, GNOME-T; Konsole uses "orden" | |
| command palette | paleta de comandos | | WT "paleta de comandos", VSC | Website agrees. |
| command history | historial de comandos | | Konsole "historial" | |
| scrollback | historial de desplazamiento | búfer de desplazamiento, scrollback | Konsole, website glossary | |
| snippet | fragmento de comandos | snippet, fragmento de código | WT "fragmentos de código"; website "fragmentos de comandos" | MyXterm snippets are commands, so "de comandos". |
| host | host | anfitrión, servidor, equipo remoto | VSC "host"; Remmina "anfitrión" | The remote machine. Never "equipo" for a remote host. |
| known hosts | hosts conocidos | | VSC "known_hosts" | File name stays. |
| computer (local) | equipo | ordenador, computadora, PC | MS-Style, MS-Learn "equipo" | "este equipo" = this computer; "este PC" only for the Windows OS name. Neutral between Spain and Latin America. |
| remote | remoto | | VSC, MS-Learn | "equipo remoto", "carpeta remota". |
| local | local | | | |
| server | servidor | | FileZilla, MS-Learn | |
| client | cliente | | | |
| jump host | host de salto | servidor de salto | website glossary | |
| bastion | bastión | | | Only in example text. |
| proxy | proxy | | | Loanword. |
| host key | clave de host | clave del servidor, clave de equipo | VSC, MS-Learn "clave de host" | Website agrees. |
| fingerprint | huella digital | huella, huella dactilar | Remmina, FileZilla, VSC | Always "huella digital" in full. |
| private key | clave privada | | Remmina, MS-Learn | |
| public key | clave pública | | Remmina, MS-Learn | |
| key pair | par de claves | | MS-Learn | |
| passphrase | frase de contraseña | frase de paso | FileZilla, VSC, MS-Learn | |
| password | contraseña | clave | all sources | "clave" is reserved for cryptographic keys. |
| credential(s) | credencial(es) | | WT, VSC, MS-Learn | |
| secret | secreto | | VSC | |
| vault | bóveda | caja fuerte, almacén | Bitwarden es-la, 1Password | "bóveda" for password-manager vaults and the MyXterm encrypted vault file. |
| store (OS credential store) | almacén | | VSC | "almacén del sistema". |
| keychain | llavero | | Apple macOS Spanish name (not opened) | Only for macOS Keychain. Not read: Apple pages; kept from the website glossary. |
| master password | contraseña maestra | | Bitwarden | |
| authentication | autenticación | | MS-Learn | |
| network level authentication | autenticación a nivel de red | | MS-Learn (RDP pages) | Abbreviation NLA stays. |
| certificate | certificado | | MS-Learn | |
| trust (verb) | confiar en | | | "De confianza" for the adjective. |
| trusted | de confianza | confiable | | "confiable" is Latin-American only. |
| connect | conectar | | WT, FileZilla "Conectar" | Button. |
| disconnect | desconectar | | | Button. |
| reconnect | reconectar | volver a conectar | WT, FileZilla | |
| connection | conexión | | | |
| connecting | conectando | | | |
| retry / try again | reintentar | volver a intentar | Remmina | "Reintentar" for the button "Retry"; the button "Try again" in the same panel reads "Volver a intentar" because `xtask l10n check` forbids two identical button labels in one file. |
| cancel | cancelar | | all | Core verb. |
| close | cerrar | | all | Core verb. |
| save | guardar | | all | Core verb. |
| delete | eliminar | borrar, suprimir | WT, VSC | Permanent removal of data. |
| remove | quitar | eliminar | VSC | Takes an item out of a list without deleting data. |
| clear | borrar | limpiar | Konsole | Clears a field or buffer. |
| add | agregar | añadir | MS-Style, WT, VSC | Latin American neutral choice. Open question for Spain. |
| new | nuevo | | | |
| edit | editar | | | |
| rename | cambiar nombre | renombrar | WT, VSC | One translation for the core verb. |
| copy | copiar | | | Core verb. |
| paste | pegar | | | Core verb. |
| cut | cortar | | | |
| duplicate | duplicar | | | |
| move | mover | | | |
| open | abrir | | | Core verb. |
| overwrite | sobrescribir | reemplazar | FileZilla, VSC | Core verb. |
| replace in place | reemplazar en su sitio | | | Open question. |
| skip | omitir | saltar | VSC; FileZilla "Saltar" | Core verb. |
| keep | conservar | mantener | | |
| keep both | conservar ambos | | | |
| resume | reanudar | continuar | FileZilla | |
| restore | restaurar | | WT | |
| reset | restablecer | reiniciar | WT | "Reiniciar" is for restart. |
| restart | reiniciar | | WT | |
| quit | salir | | | |
| import | importar | | | |
| export | exportar | | | |
| install | instalar | | | |
| update (verb) | actualizar | | | |
| deploy | implementar | desplegar, implantar | MS-Learn (Azure DevOps) | Used for installing a public key on a host. |
| run | ejecutar | | | |
| start | iniciar | | | |
| stop | detener | parar | | |
| send | enviar | | | |
| search / find | buscar | | | |
| filter | filtrar | | | |
| select | seleccionar | | | |
| choose / pick | elegir | | | |
| show / hide | mostrar / ocultar | | WT | |
| settings | configuración | ajustes, preferencias | WT, VSC | Menu "Configuración". "Preferencias" only for the stored preferences file messages. |
| setting (single) | ajuste | opción | | |
| option | opción | | | |
| default | predeterminado | por defecto, por omisión | WT, VSC | |
| advanced | avanzado | | | |
| theme | tema | | WT, VSC | |
| color scheme | combinación de colores | esquema de color | Konsole "esquema de colores" | Website agrees; "esquema" is reserved for URL scheme. |
| high contrast | contraste alto | alto contraste | Microsoft Windows Spanish wording | |
| font | fuente | tipografía, tipo de letra | WT, VSC | Search words also list "tipografía". |
| foreground / background | primer plano / fondo | | WT | |
| bell | campana | pitido | Konsole | |
| cursor | cursor | | | |
| selection | selección | | | |
| clipboard | portapapeles | | | |
| scrollbar | barra de desplazamiento | | GNOME-T | |
| menu | menú | | | |
| dialog | cuadro de diálogo | | VSC | |
| button | botón | | | |
| tooltip | información sobre herramientas | | | Rare. |
| status | estado | | | |
| identity strip | franja de identidad | | none (MyXterm term) | Non-hideable. |
| environment (PROD/STG/LAB) | entorno | ambiente | Konsole | |
| label | etiqueta | | Remmina | |
| production | producción | | | Word only; the PROD plate stays. |
| canary | canary | canario | K8s ("canary"), MS-Learn Azure DevOps | Kept English: both Spanish pages use the English word. |
| bulk / run on many hosts | ejecutar en varios hosts | | | |
| multi-input | entrada múltiple | | none | Types into every pane. Open question. |
| broadcast | difusión | broadcast | none | |
| template | plantilla | | Remmina | |
| favorite / bookmark | favorito / marcador | | Konsole, FileZilla "marcador" | |
| session tree | árbol de sesiones | | | |
| folder | carpeta | directorio | FileZilla "directorio"; Windows Spanish "carpeta" | |
| home folder | carpeta personal | directorio personal, carpeta de inicio | Windows Spanish | |
| file | archivo | fichero | website, WT, VSC | Never "fichero". |
| files panel | panel Archivos | | | |
| path | ruta | | | |
| link | enlace | vínculo | | |
| symbolic link | enlace simbólico | vínculo simbólico | FileZilla; VSC "vínculo simbólico" | |
| owner | propietario | | FileZilla | |
| permissions | permisos | | FileZilla | |
| size | tamaño | | | |
| name | nombre | | | |
| address | dirección | | | |
| port | puerto | | | |
| port forwarding | reenvío de puertos | redirección de puertos | VSC "reenvío"; Remmina "redirección" | |
| tunnel | túnel | | | |
| serial port | puerto serie | puerto en serie | MS-Style | |
| baud rate | velocidad en baudios | | | |
| parity | paridad | | | |
| upload | subir | cargar | FileZilla | |
| download | descargar | | FileZilla | |
| transfer | transferencia | | FileZilla | |
| queue | cola | | FileZilla | |
| log (record) | registro | log | FileZilla, Remmina | Session logging: "registro de sesiones". |
| logging | registro | | | |
| output | salida | | | |
| input | entrada | | | |
| error | error | | | |
| warning | advertencia | | | |
| timeout | tiempo de espera | | | |
| interval | intervalo | | | |
| agent (ssh-agent) | agente | | | |
| engine | motor | | | "motor SSH integrado". |
| built-in | integrado | incorporado | | |
| system (OS) | sistema | | | |
| update (noun) | actualización | | | |
| version | versión | | | |
| release candidate | versión candidata | candidata a versión final | website | |
| administrator | administrador | | | |
| elevated | con privilegios elevados | | | |
| user | usuario | | | |
| username | nombre de usuario | | | |
| account | cuenta | | | |
| device | dispositivo | | | |
| network | red | | | |
| encrypted / unencrypted | cifrado / sin cifrar | | Remmina | "texto sin cifrar" for plain text. |
| helper (bundled program) | auxiliar | asistente | | "asistente" is reserved for wizards. |
| file manager | administrador de archivos | gestor de archivos | | |
| card (UI) | tarjeta | | none | Open question. |
| shortcut | atajo | | | |
| key (keyboard) | tecla | | | |
| keyboard-interactive | keyboard-interactive | | | Protocol term. |
| case sensitive | distinguir mayúsculas | | Konsole | |
| regular expression | expresión regular | | WT, Konsole | Short label "regex" in toolbars. |
| unsaved | sin guardar | | | |
| read-only | de solo lectura | | | |
| unavailable | no disponible | | | |
| empty | vacío | | | |
| waiting | en espera | | | |
| installed | instalado | | | |
| open source / free | gratuito | | | |

## Never changed by the review

Entries keep `src`, keys, `ctx`, `kind`, `{placeholders}`, `\n`, key names, PROD/STG/LAB plates and product/protocol names. All entries stay `draft = "machine"`.
