# Spanish (es) open questions for a native reviewer

All entries stay `draft = "machine"`. Nothing here was reviewed by a native speaker.

## Terminology to decide

1. **Spain vs Latin America:** "Agregar" (MS neutral, Windows Terminal, VS Code) vs "Añadir" (Spain). Kept "Agregar".
2. **"Configuración"** vs "Ajustes" vs "Preferencias" for the settings page. Kept "Configuración" (WT, VS Code); "preferencias" only for the preferences file messages.
3. **"terminal" gender:** masculine "el terminal" (WT, VS Code, Konsole) vs "la terminal" (GNOME Terminal, common in Latin America). Kept masculine.
4. **"bóveda"** (Bitwarden es-la, 1Password) vs "caja fuerte" for the vault. Kept "bóveda".
5. **"tarjeta"** for the UI "card" (11 uses): is "tarjeta" natural, or should it be "panel informativo"/"cuadro"?
6. **"pestaña en frío"** for a cold (restored but not connected) tab. No existing Spanish UI uses it; alternatives: "pestaña en espera", "pestaña sin conectar".
7. **"entrada múltiple"** (multi-input) and **"difusión"** (broadcast): do network engineers say "difusión" in this sense, or keep "broadcast"?
8. **"canary"** kept English (Kubernetes and Azure DevOps Spanish pages use it); "canario" rejected. Confirm.
9. **"switch/router/firewall"** kept in English (draft had conmutador/enrutador/cortafuegos). Confirm for the target audience.
10. **"host"** for remote machine vs "equipo" (computer) vs "servidor". Kept "host" for remote and "equipo" for local; check the sentence "este equipo" next to "equipo remoto".
11. **"enlace simbólico"** (FileZilla) vs "vínculo simbólico" (VS Code).
12. **"carpeta personal"** vs "directorio personal" for the home folder (draft mixed three forms).
13. **"Reemplazar en su sitio"** (replace in place): is "en su sitio" natural, or "reemplazar directamente"?
14. **"Espacio"** for the Space key; Microsoft uses "Barra espaciadora". Key names Ctrl/Shift/Enter/Delete are kept English as printed in the app.
15. **"contraseña" vs "clave":** "clave" is reserved for cryptographic keys. Check "frase de contraseña" for passphrase.
16. **"solicitud" vs "aviso" vs "prompt":** password and sign-in dialogs are "solicitud"; informational messages "aviso"; shell prompt stays "prompt".
17. **Plural "many" forms:** Spanish needs `many` (millions: "{n} de ..."); the catalog stores the same text as `other`. Counts below 1,000,000 are not affected.
18. **"huella digital"** vs "huella dactilar" for SSH fingerprints; Remmina, FileZilla and VS Code use "huella digital".
19. **"contraseña maestra"** and "frase de contraseña": confirm against 1Password/Bitwarden es.
20. **"Contraste alto"** vs "Alto contraste" for the theme (changed to the Windows wording "Contraste alto").
21. **"Volver a intentar"** next to "Reintentar": two retry buttons in the same panel cannot share a label by the l10n check.
22. **Button length:** 23 button/menu strings exceed 160 % of the English and 12 characters (warnings only); typical examples "Cambiar nombre de pestaña…", "Mover pestaña a la izquierda". Check layout in the real UI.

## Website must follow (disagreements, the app wins)

- The website glossary says "app UI labels stay English"; the app UI is now translated, so that sentence should be removed.
- Website uses "fragmentos de comandos" for snippets and the app agrees; WT says "fragmentos de código" (not adopted).
- Website says "versión candidata"; the app now matches (release candidates).
- Register: website prefers impersonal; the app uses usted-imperative for instructions. Website text should allow usted-imperative.
- App uses "contraste alto" and "combinación de colores" for the theme terms; check the website pages for "alto contraste"/"esquema de colores".
- The app keeps `canary`, `shell`, `prompt`, `host` in English; the website should list them under "Never translated".
- "carpeta personal" for the home folder, "enlace simbólico", "administrador de archivos" are not in the website glossary and should be added.

## Not done

- WinSCP and Apple (macOS Keychain) wording were not read: WinSCP is only distributed as a zip/DLL; Apple pages not opened. Spain style-guide PDF downloaded but not read.
- No native-speaker review, no layout check in the running app.
