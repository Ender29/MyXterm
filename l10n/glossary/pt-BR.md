# Brazilian Portuguese (pt-BR) app glossary

Status: machine draft, researched against public Brazilian Portuguese UIs and documentation (pt-BR resources only, not pt-PT). Not reviewed by a native speaker (see `pt-BR-open-questions.md`). Target: Brazilian Portuguese as written in Brazilian software UIs. The website glossary `website/i18n/glossary.pt-BR.md` makes the same register choice but disagrees on a few terms (listed in the open-questions file).

## Conventions

- **Register:** "você", never "tu" or "o senhor". Labels, buttons and menu items use the bare infinitive ("Salvar", "Nova aba", "Copiar"); sentences that address the reader use the imperative of "você" ("Escolha…", "Pressione…", "Digite…"). Passive or impersonal forms are fine for status messages ("Não foi possível salvar").
- **Quotes:** curly “…” for quoted names and UI labels. No ASCII `"` in translations. Inner quotes ‘…’ if ever needed.
- **Ellipsis:** one character "…", no space before it ("Configurações…").
- **Dash and separators:** no spaced em dash is added where the English uses a colon; "·" separators keep their spaces.
- **Numbers:** decimal comma, thousands separated by a dot or a no-break space; "{pct}%" without space (as the English). No comma before "e", "ou", "nem" in lists.
- **Capitalization:** sentence case for buttons, menu items, titles and settings ("Nova aba", not "Nova Aba"); only the first word and proper nouns are capitalized. After a colon the text continues in lower case. Month abbreviations lower case with a dot ("jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.", "dez.").
- **Punctuation:** "p. ex." for "e.g."; "etc."
- **Compounds and loanwords:** established loanwords stay (host, shell, jump host, proxy, log, keepalive, switch, roteador, firewall, broadcast, script, build, release, prompt only for the shell prompt). "Download" as a noun in the size line is kept; the verb is "baixar". Upload is "enviar".
- **Key names stay English** exactly as printed in the app (`Ctrl`, `Shift`, `Alt`, `Enter`, `Delete`, `Esc`, `Tab`, `Insert`, `PgUp`/`PgDn`, `Caps Lock`, `Option`, `⌘`), the same as the website glossary. Microsoft's Brazilian style guide spells some out ("Control", "Barra de espaços"), but this app prints the English caps in shortcut hints and in the keyboard-hint strings. Open question: the Space key in running text.
- **Gender of loanwords:** "o build", "o host", "o shell", "o log", "o jump host", "a release" (as the website: "esta release").
- **Never translated:** MyXterm, SSH, SFTP, SCP, FTP, FTPS, RDP, VNC, Telnet, mosh, X11, WSL, PowerShell, OpenSSH, ProxyJump, SOCKS, Commander, Bitwarden, 1Password, KeePassXC, TigerVNC, RealVNC, TightVNC, UltraVNC, XQuartz, Remmina, FreeRDP, Windows App, PuTTY, MobaXterm, SecureCRT, Homebrew, MacPorts, Flatpak, AppImage, Finder, Wake-on-LAN, ZMODEM, TLS, NLA, known_hosts, and the environment plates PROD, STG, LAB, ADMIN, LOCAL, LEGACY, LAN, TELNET.

## Sources

Only pages that were actually opened (plain text, .po, .resw, .json, HTML or PDF read as text):

- **MS-Style** = Microsoft Brazilian Portuguese Style Guide, https://download.microsoft.com/download/8/e/3/8e349e32-9eb9-4b63-9909-7586b94a24dd/por-bra-StyleGuide.pdf (56 pages read as text: "você", infinitive labels, capitalization, punctuation, keyboard keys, terminology).
- **WT** = Windows Terminal pt-BR `Resources.resw` and the en-US counterparts, `https://raw.githubusercontent.com/microsoft/terminal/main/src/cascadia/{TerminalApp,TerminalConnection,TerminalControl,TerminalSettingsEditor,TerminalSettingsModel,UIHelpers,CascadiaPackage}/Resources/{pt-BR,en-US}/Resources.resw`
- **VSC** = VS Code pt-BR language pack, https://raw.githubusercontent.com/microsoft/vscode-loc/main/i18n/vscode-language-pack-pt-BR/translations/main.i18n.json
- **KON** = Konsole, https://invent.kde.org/utilities/konsole/-/raw/master/po/pt_BR/konsole.po
- **GNT** = GNOME Terminal, https://gitlab.gnome.org/GNOME/gnome-terminal/-/raw/master/po/pt_BR.po
- **REM** = Remmina, https://gitlab.com/Remmina/Remmina/-/raw/master/po/pt_BR.po
- **FZ** = FileZilla (Debian source mirror), https://sources.debian.org/data/main/f/filezilla/3.72.1-1/locales/pt_BR.po
- **MS-Learn** = https://learn.microsoft.com/pt-br/windows-server/administration/openssh/openssh_keymanagement , .../openssh_overview , .../openssh_server_configuration , .../openssh_install_firstuse ; https://learn.microsoft.com/pt-br/azure/virtual-desktop/users/connect-remote-desktop-client ; https://learn.microsoft.com/pt-br/windows-server/remote/remote-desktop-services/clients/remote-desktop-allow-access ; https://learn.microsoft.com/pt-br/windows/terminal/ , .../customize-settings/actions , .../panes ; https://learn.microsoft.com/pt-br/azure/devops/pipelines/process/deployment-jobs (canário).
- **Apple** = https://support.apple.com/pt-br/guide/keychain-access/kyca1083/mac , .../kyca2429/mac ; https://support.apple.com/pt-br/guide/terminal/welcome/mac ; https://support.apple.com/pt-br/guide/mac-help/mchlp1066/mac , .../mchlp1041/mac , .../mchlp1203/mac ; https://support.apple.com/pt-br/guide/applestyleguide/welcome/web ; plus the Remote Access (Acesso Remoto) and file permissions support pages.
- **Website** = `website/i18n/glossary.pt-BR.md` in this repository.
- **Draft** = the existing machine draft in `l10n/app/pt-BR.toml` before this review (the term frequency counts below are from it).
- **Not read:** WinSCP (only distributed as a zip, skipped on instruction), PuTTY/KiTTY translations, the Kubernetes pt-br deployment page (404).

## Terms

| English | Chosen | Rejected | Sources | Note |
|---|---|---|---|---|
| tab | aba | guia | KON, GNT, Apple Terminal ("abas"), Website, Draft (186 uses) | WT, FZ and VS Code (342 "guia" vs 3 "aba") say "guia". Kept "aba" as the Brazilian browser/terminal term. Open question. |
| cold tab | aba a frio | aba fria, aba em espera | Draft | Restored but not connected tab. No UI precedent. Open question. |
| pane | painel | divisão, quadro | WT, MS-Learn (terminal/panes), Website | |
| split (verb) | Dividir | Separar | WT, MS-Learn | "Dividir à direita", "Dividir para baixo". |
| session | sessão | | WT, KON, REM, FZ | sessão SSH, sessão PROD, sessões salvas, sessão remota. |
| saved session | sessão salva | | REM, Draft | |
| window | janela | | all | |
| sidebar | barra lateral | | VSC, WT | "barra lateral Sessões". |
| workspace | espaço de trabalho | workspace | VSC (mixed), Draft | WT keeps "workspace". Open question. |
| folder | pasta | diretório | Apple, MS-Style, WT, FZ | "diretório" kept only for "diretório inicial" (start directory) and the control-socket directory. |
| home folder | pasta pessoal | pasta inicial, home | Apple ("pasta pessoal"), FZ | "diretório inicial" = start directory of WSL, a different thing. |
| file | arquivo | ficheiro | all pt-BR | |
| file name | nome do arquivo | | WT, FZ | |
| files panel | painel Arquivos | | Draft | Feature name, capital A. |
| clipboard | área de transferência | | WT, KON, GNT, MS-Style | |
| copy | Copiar | | WT, KON, GNT, FZ | core button verb |
| paste | Colar | | WT, KON, GNT | core button verb |
| paste protection | proteção de colagem | | Website | |
| cut | Recortar | | MS-Style | |
| select all | Selecionar tudo | | WT, KON | |
| find | Localizar | Procurar, Buscar | WT, KON | Settings search is "Pesquisar". |
| search | Pesquisar | Buscar | WT, VSC, Apple | |
| filter | Filtrar | | VSC, FZ | |
| save | Salvar | Guardar, Gravar | WT, KON, GNT, FZ, MS-Style | core button verb. "gravar" only for writing bytes to disk/log file in running text. |
| save as | Salvar como | | WT | |
| cancel | Cancelar | | all | core button verb |
| delete | Excluir | Apagar, Deletar, Eliminar | GNT, KON, FZ, WT | core button verb. "Remover" for removing a list entry or host key. |
| remove | Remover | | FZ, KON | |
| close | Fechar | | all | core button verb |
| connect | Conectar | | WT, REM, FZ | core button verb |
| disconnect | Desconectar | | REM, FZ | core button verb |
| reconnect | Reconectar | | REM, FZ | |
| overwrite | Substituir | Sobrescrever | FZ, WT | Button. Remmina says "Sobrescrever"; "substituir" is shorter and used by FileZilla. |
| replace | Substituir | | FZ, WT | |
| skip | Pular | Ignorar | FZ ("Pular") | "Ignorados: {list}" kept for skipped files in a result list. |
| rename | Renomear | | FZ, KON, WT | core button verb |
| open | Abrir | | all | core button verb |
| OK | OK | | MS-Style | core button verb |
| try again | Tentar novamente | Tentar de novo | MS-Style, WT, FZ | "de novo" replaced by "novamente" everywhere. Sentences: "tente novamente". |
| retry | Repetir | Tentar novamente | FZ | Distinct label because the l10n check forbids two buttons with the same text in a file where the English differs. |
| back | Voltar | | WT | |
| next / previous | Próximo / Anterior | | WT | |
| done | Concluído | | WT | |
| apply | Aplicar | | all | |
| import | Importar | | FZ | |
| export | Exportar | | FZ | |
| edit | Editar | | all | |
| add | Adicionar | Incluir | WT, FZ | |
| new | Novo / Nova | | all | "Nova aba", "Novo túnel" by noun gender. |
| settings | Configurações | Ajustes, Opções | WT, KON, FZ | "Preferências" for the preferences file messages. |
| preferences | preferências | | Apple, KON | |
| options | Opções | | FZ, KON | |
| advanced | Avançado | | WT | "SSH avançado". |
| appearance | Aparência | | WT, Apple | |
| language | Idioma | Língua | WT, MS-Style | |
| theme | Tema | | WT | |
| colour scheme | esquema de cores | | WT, KON | |
| dark / light | Escuro / Claro | | WT | |
| high contrast | alto contraste | contraste elevado | WT, MS-Style | |
| font | fonte | tipografia | WT, KON, GNT | |
| zoom | zoom | | WT | "Ampliar zoom", "Reduzir zoom". |
| interface | interface | | MS-Style | |
| menu | menu | | all | |
| shortcut | atalho | | WT, KON | "atalho de teclado". |
| terminal | terminal | | all | Masculine: "o terminal". |
| local terminal | terminal local | | WT, KON | |
| shell | shell | | WT, GNT | Masculine. "shell de administrador". |
| prompt (shell) | prompt | | WT, KON | Only the shell prompt. |
| prompt (password dialog) | solicitação | prompt | MS-Style, FZ | "solicitação de senha", "solicitação do sistema". |
| command | comando | | all | |
| command line | linha de comando | | WT | |
| command history | histórico de comandos | | VSC | |
| command palette | paleta de comandos | | VSC, MS-Learn, Website | |
| scrollback | histórico de rolagem | | KON, GNT, Website | |
| bell | sino | campainha | WT | Plate on the strip; "campainha" (KON, GNT) too long. |
| cursor | cursor | | WT | |
| selection | seleção | | WT | |
| output | saída | | WT | |
| input | entrada | | WT | |
| multi-input | entrada múltipla | difusão | Draft | WT says "difusão" for broadcast input. Open question. |
| broadcast | Broadcast | Transmitir | Draft | Wake-on-LAN broadcast address field. |
| log (noun) | log | registro | FZ, MS-Style | "pasta de logs", "formato do log". |
| logging (feature) | registro em log / Registro | | Draft | Settings section "Registro". |
| audit record | registro de auditoria | | Draft | |
| timestamp | carimbo de data/hora | timestamp | MS-Style | |
| local time | hora local | | WT | |
| host | host | máquina, hospedeiro | REM, FZ | Masculine. |
| remote computer | computador remoto | | MS-Learn | |
| remote desktop | área de trabalho remota | desktop remoto | MS-Learn, MS-Style | |
| server | servidor | | all | |
| client | cliente | | all | |
| address | endereço | | all | |
| port | porta | | all | "porta serial". |
| serial port | porta serial | | WT, KON | |
| baud | velocidade (baud) | | KON | |
| network | rede | | all | |
| proxy | proxy | | FZ, REM | "host do proxy", "comando de proxy". |
| jump host | jump host | host de salto | Website, MS-Learn | |
| tunnel | túnel | | REM | |
| port forwarding | encaminhamento de porta | | REM, FZ | "Encaminhamentos" for the tab. |
| forward (noun) | encaminhamento | | REM | |
| listener | listener | escuta | Draft | Remmina/FZ say "em escuta" for the state. Open question. |
| agent | agente | | MS-Learn | "agente SSH". |
| agent forwarding | encaminhamento de agente | | MS-Learn | |
| keepalive | keepalive | | | Technical name kept. |
| timeout | tempo limite | | MS-Style | "tempo esgotado" for a timed-out state. |
| compression | compressão | | FZ | |
| encryption | criptografia | encriptação | MS-Style, Apple | "sem criptografia" = unencrypted. |
| unencrypted | sem criptografia | | Draft | |
| authentication | autenticação | | MS-Learn | "autenticação em nível de rede" (NLA). |
| sign in (verb) | Entrar | Logar | MS-Style | Noun "login" accepted ("nome de login"). |
| sign-in / login | login | | FZ | |
| user name | nome de usuário | | MS-Style | |
| user | usuário | | all | |
| password | senha | | MS-Style, WT, Apple | |
| master password | senha mestra | | | 1Password/Bitwarden wording not verified; used in the draft. |
| passphrase | frase secreta | senha da chave, frase-senha | VSC, MS-Learn | The draft used "senha da chave", which blurs with password. Changed everywhere, including key tags. Open question. |
| credential | credencial | | MS-Learn | |
| secret | segredo | | Website | |
| vault | cofre | | Website | 1Password/Bitwarden pt-BR pages were not read. |
| keychain | chaveiro | Acesso às Chaves | REM ("chaveiro do GNOME"), Website | Apple calls the macOS app "Acesso às Chaves" (Apple). "chaveiro do sistema" is the generic term. Open question. |
| OS keychain / credential store | armazenamento de credenciais | | MS-Style | |
| key (cryptographic) | chave | | MS-Learn | "chave SSH", "arquivo de chave". |
| key pair | par de chaves | | MS-Learn | |
| private key | chave privada | | MS-Learn | |
| public key | chave pública | | MS-Learn | |
| host key | chave de host | chave do host | MS-Learn, VSC, FZ | |
| known hosts | hosts conhecidos | | | Matches the file name known_hosts. |
| fingerprint | impressão digital | digital | FZ, REM, Website | |
| certificate | certificado | | MS-Learn | |
| trusted / trust | confiável / confiar | | MS-Learn | "Confiar e salvar", "Confiar uma vez". |
| first use | primeiro uso | | Draft | |
| algorithm | algoritmo | | MS-Learn | "algoritmos legados". |
| key exchange | troca de chaves | | | |
| SSH engine | motor SSH | mecanismo | Website | "motor SSH integrado". |
| built-in | integrado | embutido | WT, VSC | |
| system app | aplicativo do sistema | app do sistema | WT, KON, GNT, FZ, REM, MS-Style | Apple alone says "app". Changed from the draft's "app" (47 uses). "Windows App" stays (product name). |
| application | aplicativo | app | WT, KON, GNT, FZ, REM, MS-Style | Open question: "app" is common in consumer Brazilian UIs. |
| program | programa | | all | |
| editor | editor | | all | |
| plain text | texto simples | texto puro | MS-Style | |
| default | padrão | | all | "por padrão". |
| enabled / on | Ativado | Ligado | MS-Style, Apple | All "ligado/desligado" replaced. |
| disabled / off | Desativado | Desligado | MS-Style, Apple | "o computador foi desligado" (powered off) kept. |
| enable / turn on | ativar | ligar | MS-Style | |
| allow | permitir | | | |
| block / refuse | bloquear / recusar | | | "recusado" for refused connections. |
| required | obrigatório | | | |
| optional | opcional | | | |
| empty | vazio | | | |
| unknown | desconhecido | | | |
| available / unavailable | disponível / indisponível | | | |
| error | erro | | | |
| warning | aviso | | | |
| failed | falhou | | | "Não foi possível …" for "Couldn't …". |
| couldn't / can't | Não foi possível / Não é possível | | MS-Style | |
| transfer | transferência | | FZ | |
| upload | enviar | fazer upload | FZ | "Enviando…", "enviado". |
| download | baixar | | FZ | "Baixando…". "download {size}" kept as a noun in the update line. |
| queue | fila | | FZ | "na fila". |
| conflict | conflito | | | |
| permissions | permissões | | Apple | |
| owner | proprietário | | Apple | |
| group | grupo | | Apple | |
| symbolic link | link simbólico | | | |
| hidden | oculto | | Apple | |
| subfolder | subpasta | | | |
| drag and drop | arrastar e soltar | | WT | |
| double-click | clique duplo → "clicar duas vezes" | | | "clique duas vezes" in sentences. |
| right click | clique direito | | | |
| keyboard | teclado | | | |
| mouse | mouse | | | |
| screen | tela | | MS-Style | "Compartilhamento de Tela" (Apple, Screen Sharing). |
| restart | Reiniciar | | | |
| quit | Sair | | | |
| minimize | Minimizar | | | |
| update (noun) | atualização | | | |
| version | versão | | | |
| release | release | lançamento | Website | Feminine. "Lançada em {date}" in release lines. |
| pre-release / preview | pré-lançamento / prévia | | Website | |
| build | build | compilação | Website | Masculine ("este build"). |
| canary | canário | canary | MS-Learn (Azure DevOps "estratégia de implantação canário") | "canário PROD". Open question. |
| production | produção | | all | PROD plate stays. |
| staging | preparação | | | The STG plate stays. |
| environment | ambiente | | MS-Style | |
| label (environment label) | rótulo | etiqueta | MS-Style | The draft mixed "etiqueta" and "rótulo". Unified. |
| identity strip | faixa de identidade | | Website | |
| card (UI card) | card | cartão | Draft | "cartão" evokes a payment card. Open question. |
| badge / tag | etiqueta (key tag) | | | Only for the small key-state tags; see label. |
| tooltip / hint | dica | | | |
| notes | notas | | | |
| session log | log da sessão | | | |
| report | relatório | | | |
| portable | portátil | | | "pasta de dados portátil". |
| Wake-on-LAN | Wake-on-LAN | | | Kept. |
| magic packet | pacote mágico | | | |
| sign out | Sair | | | |
| administrator | administrador | | MS-Style | "shell de administrador". |
| elevated | elevado | | MS-Style | "janela elevada". |
| Explorer | Explorador de Arquivos | Explorer | Windows pt-BR | |
| Notepad | Bloco de Notas | | Windows pt-BR | |
| Trash | Lixeira | |  | |
| Screen Sharing | Compartilhamento de Tela | | Apple | |
| Remote Login / Access | Acesso Remoto | Login Remoto | Apple | |
| Downloads folder | pasta Downloads | | | Name of the folder in the OS. |
| default app | aplicativo padrão | | | |
| permission prompt | solicitação de permissão | | | |
