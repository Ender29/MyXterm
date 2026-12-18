# Brazilian Portuguese (pt-BR) open questions for a native reviewer

All entries stay `draft = "machine"`. Nothing here was reviewed by a native speaker.

## Terminology to decide

1. **"aba" vs "guia"** for tab. Kept "aba" (Konsole, GNOME Terminal, macOS Terminal, browsers, website glossary, 186 draft uses). Windows Terminal, FileZilla and VS Code (342 vs 3) say "guia". Confirm that "aba" reads naturally to Windows users.
2. **"aplicativo" vs "app".** Changed 47 draft uses of "app" to "aplicativo" (Windows Terminal, Konsole, GNOME Terminal, Remmina, FileZilla and the Microsoft style guide). Apple and many consumer UIs say "app". Some buttons and strips may now be longer; confirm the preference.
3. **"frase secreta"** for passphrase (VS Code, Microsoft Learn OpenSSH pages) instead of the draft's "senha da chave" (confusable with the account password). Alternatives: "frase de senha", "frase-senha". Includes the key tags "COM/SEM FRASE SECRETA".
4. **"chaveiro" vs "Acesso às Chaves"** for the OS keychain. Apple's Brazilian pages call the macOS app "Acesso às Chaves" and the stored items "chaves"; Remmina says "chaveiro do GNOME". Kept the generic "chaveiro do sistema". On macOS, should the strings say "Acesso às Chaves"?
5. **"aba a frio"** for a cold (restored but not connected) tab. No existing UI uses it. Alternatives: "aba em espera", "aba sem conexão".
6. **"card"** for the UI card (the draft mixed "cartão" and "card"). "cartão" suggests a payment card, so it was normalized to "card" (plural "cards"). Alternatives: "painel de aviso", "quadro".
7. **"entrada múltipla"** (multi-input) and **"Broadcast"**. Windows Terminal says "difusão" for broadcast input. Do network engineers prefer "difusão" or "broadcast"?
8. **"canário"** for canary (Microsoft Azure DevOps Learn page: "estratégia de implantação canário"). Is "canary" kept in English better for SRE readers? Plate text "canário PROD".
9. **"listener"** vs "escuta" (Remmina/FileZilla say "em escuta"). Kept "listener" in two entries (d5e4d3, 1d99af); decide.
10. **"workspace"**: "espaço de trabalho" (draft, VS Code partly) vs "workspace" (Windows Terminal keeps the English word).
11. **"Entrar" vs "Fazer login"** for sign in. Buttons use "Entrar"; running text uses "fazer login"/"login". Confirm the mix.
12. **"Tentar novamente" (Try again) vs "Repetir" (Retry).** Two buttons in the same file need different labels (checked by `xtask l10n check`); "Repetir" was chosen for Retry. Native check wanted.
13. **"Substituir"** for the Overwrite button (FileZilla, Windows Terminal) vs "Sobrescrever" (Remmina).
14. **"Pular"** for Skip (FileZilla) vs "Ignorar". "Ignorados" is used in result lists.
15. **"Sino"** for the bell plate (Windows Terminal) vs "campainha" (Konsole, GNOME Terminal). Chosen for length.
16. **"Espaço"** for the Space key in running text (hint 00cea2). Microsoft uses "Barra de espaços". All other key names stay English.
17. **"ligado/desligado" → "Ativado/Desativado"** everywhere (Microsoft, Apple). "o computador foi desligado" (powered off) kept. Native check on tone for the toggles.
18. **"log" vs "registro".** "log" for files and folders ("pasta de logs"), "Registro" for the settings section and TLS record ("registro TLS"). Confirm that "registro TLS" is clear (it is the record of hosts that used TLS).
19. **"build" gender:** masculine ("este build"), as the website glossary says "build de prévia".
20. **"jump host", "host", "shell", "proxy", "keepalive"** kept English as technical terms. Confirm.
21. **"Explorador de Arquivos"** and "Bloco de Notas" as the Windows names; confirm against current Windows 11 pt-BR.
22. **"impressão digital"** for SSH fingerprints (FileZilla, Remmina); "digital" alone rejected.
23. **Plural "many" forms:** pt-BR needs `many` for large round numbers ("{n} de itens"); the catalog stores the same text as `other`. Counts below 1,000,000 are not affected.
24. **"solicitação" vs "prompt"** for password dialogs: "solicitação de senha". "prompt" only for the shell prompt.
25. **Safety wording left as is:** the draft's safety texts were not softened or rewritten. A few use the past tense where the English implies an action just taken (for example 200e26 "entrou"); worth a native read.
26. **Decimal and number format** in size and speed placeholders (the placeholders carry their own formatting from the app; nothing to change in the catalog).

## Website must follow

The website glossary `website/i18n/glossary.pt-BR.md` was written before the app UI was localized. It conflicts with this glossary in these points:

1. It states that **app UI labels stay in English**. The app UI is now fully translated (7 languages); the glossary should say so.
2. "aba" and "painel" agree with the app. The website should not move to "guia" unless the app does (open question 1).
3. It does not define **"frase secreta"** (passphrase); the website should use the same term as the app.
4. It does not use **"aplicativo"**; the app now says "aplicativo" for "app" except "Windows App". The website text should be consistent.
5. It uses **"chaveiro do sistema"** (same as the app) but the macOS wording "Acesso às Chaves" is not covered.
6. **"canário"**, **"aba a frio"**, **"card"**, **"rótulo"** (environment label), **"Ativado/Desativado"**, **"Entrar"** and **"Tentar novamente"** are not in the website glossary.
7. The website says "build de prévia" and "esta release"; the app uses "este build" (masculine) and "release" feminine. Consistent, but "build" should be added.
