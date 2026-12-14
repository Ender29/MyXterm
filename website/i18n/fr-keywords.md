# French keyword brief for myxterm.org/fr/

How French-speaking network engineers, sysadmins and SREs (France, Belgium, Switzerland, Quebec) search for this kind
of tool, and which phrase each translated page is written around. Written on 28 November 2026, before the French
titles and headings.

MobaXterm's maker, Mobatek, is a French company (Toulouse, per its own "About us" page, mobatek.net/aboutus.html), and
French download portals list MobaXterm prominently (clubic.com, presse-citron.net, snippets). French readers are likely
to know MobaXterm well, so "alternative à MobaXterm" matters more here than in other languages; the same naming rules
apply (an alternative, never a version or a clone).

**Evidence.** No keyword-volume data was available (Google Keyword Planner needs an account: an owner action; Google
Search Console has no French data until /fr/ is indexed). Each term below is marked:

- **observed**: the phrase appears in the title or text of a French page found on 28 November 2026 (source given);
- **observed (snippet)**: seen in a search result title or summary, the page itself was not opened;
- **guess**: a natural phrasing for this audience that was not seen in a source. Treat it as a hypothesis to check
  against Keyword Planner and, after launch, against Search Console queries for /fr/.

Nothing here says how often a phrase is searched. Rankings are measured after launch, not assumed.

## Terms

| Term | Status | Source / note |
|---|---|---|
| gestionnaire de connexion(s) SSH | observed (snippet) | korben.info, "SSH Pilot – Un super gestionnaire de connexion SSH pour Linux / macOS" (result title) |
| gestionnaire d'accès SSH | observed (snippet) | korben.info, "Sshs – Le gestionnaire d'accès SSH" |
| centraliser vos connexions | observed (snippet) | korben.info, "MRemoteNG – Un outil pour centraliser vos connexions multi protocoles" |
| gérer toutes vos connexions SSH | observed (snippet) | korben.info, "Un terminal pour gérer toutes vos connexions SSH avec export d'écran" |
| alternatives à PuTTY | observed (snippet) | thectoclub.com/fr, "meilleures alternatives putty" (URL slug of a French article); the site avoids "meilleur" |
| client SSH (gratuit) | observed (snippet) | presse-citron.net and journaldugeek.com PuTTY download pages; hostinger.com/fr tutorial "connexion SSH Windows PuTTY" |
| clients FTP / client FTP pour Mac | observed (snippet) | clubic.com, "Clients FTP : 26 logiciels à télécharger pour Windows, Mac, iOS, Android et Linux"; digitiz.fr, "8 clients FTP gratuits en 2026 (PC et Mac)" |
| client SFTP pour Mac | guess | built from the FTP titles above; App Store FR lists "sFTP Client" |
| alternative à MobaXterm | guess | no French title seen; English "MobaXterm alternatives mac" results (macpaw.com, alternativeto.net) dominate French searches |
| alternative à MobaXterm pour Mac / pour Linux | guess | MobaXterm itself is Windows-only (Mobatek changelog, cited on the pages) |
| Existe-t-il un MobaXterm pour Mac ? | guess | question form; used only as a question answered with the sourced fact |
| client SSH à onglets / terminal à onglets | guess | French write-ups say "onglets" for terminal tabs (thectoclub.com/fr, snippet) |
| client SFTP pour Ubuntu | guess | |
| alternative à SecureCRT / à Termius | guess | the English product names are used unchanged in French IT texts |
| hôte de rebond, serveur de rebond, bastion | guess | French admins write "rebond" or "bastion"; the site writes "hôte de rebond" (ProxyJump stays) |
| console série | guess | standard French term ("câble console" in network-gear manuals) |

Context, not for the pages: French search results for these queries also list Solar-PuTTY, KiTTY, SuperPuTTY,
mRemoteNG, Tabby, electerm, FileZilla, Cyberduck and SSH Pilot. The comparison pages compare only the products the
English pages compare.

## One primary phrase per page

Same rule as the English map in website/README.md ("Search terms"): primary phrase first in the title (at most 60
characters, brand last), in the description (at most 155), the H1 and the first sentence; secondary phrases a few
times as natural sentences. No phrase makes a claim stronger than the English page.

| Page | Primary | Secondary |
|---|---|---|
| /fr/ | client SSH gratuit et gestionnaire de connexions | gestionnaire de connexions SSH; terminal à onglets; alternative à MobaXterm |
| /fr/download | télécharger MyXterm | client SSH pour Windows, macOS et Linux |
| /fr/download-windows | client SSH et SFTP gratuit pour Windows | client SFTP pour Windows; alternative à PuTTY |
| /fr/download-macos | client SSH et SFTP gratuit pour Mac | client SFTP pour Mac; « Existe-t-il un MobaXterm pour Mac ? » (only as a question, FAQ) |
| /fr/download-linux | client SSH et SFTP gratuit pour Linux | client SFTP pour Ubuntu; gestionnaire de connexions SSH pour Linux |
| /fr/mobaxterm-alternative | alternative à MobaXterm pour Mac et Linux | alternative open source à MobaXterm |
| /fr/ssh-client-mac-linux | client SSH pour Mac et Linux | gestionnaire SSH pour Mac; terminal à onglets |
| /fr/termius-securecrt-alternative | alternative à Termius et SecureCRT | alternative à Royal TS; clients SSH comparés |
| /fr/alternatives | alternatives à PuTTY, Termius, SecureCRT | gestionnaires de connexions comparés |
| /fr/faq | question forms: « MyXterm est-il gratuit ? », « Existe-t-il un MobaXterm pour Mac ou Linux ? » | où sont stockés les mots de passe SSH |
| /fr/articles/free-ssh-connection-manager | client SSH gratuit (paired with gestionnaire SSH: title « Client et gestionnaire SSH gratuits », after the Search Console query « gestionnaire ssh », 2026-12) | gestionnaire de connexions SSH; client SSH pour Windows, Mac et Linux; alternative à PuTTY / PuTTY pour Mac; alternative à MobaXterm pour Mac (FAQ question); client SSH et SFTP; open source; sans abonnement ni compte |
| /fr/articles/is-myxterm-safe-to-install | MyXterm est-il sûr (title: « MyXterm est-il sûr ? », H1 and first FAQ question: « MyXterm est-il sûr à installer ? ») | « Windows a protégé votre ordinateur » (SmartScreen title, Windows fr); « développeur non identifié » / « endommagé » (macOS alerts, link to /fr/articles/macos-app-is-damaged); app Mac signée et notarisée; vérifier la notarisation (spctl, codesign); MyXterm dans le Microsoft Store / Homebrew (only « avec RC1 »); somme de contrôle SHA256SUMS |
| /fr/articles/mobaxterm-for-mac | « Existe-t-il un MobaXterm pour Mac ? » (question form only; title « MobaXterm pour Mac ? Alternatives gratuites 2026 ») (guess) | alternative à MobaXterm pour Mac (guess); alternative gratuite à MobaXterm pour Mac (FAQ question, guess); « Existe-t-il une version de MobaXterm pour macOS ? » (FAQ, guess); XQuartz, Partage d’écran (guess) |
| /fr/articles/move-mobaxterm-sessions-to-mac-linux | exporter vos sessions MobaXterm (title; H1: « Comment transférer vos sessions MobaXterm vers un Mac ou Linux ») (guess) | transférer les sessions MobaXterm vers Mac ou Linux (guess); « Où MobaXterm stocke-t-il ses sessions ? » (FAQ, guess); comment exporter les sessions MobaXterm (FAQ, guess); MobaXterm.ini (guess) |
| /fr/articles/termius-without-account-or-subscription | Termius sans compte ni abonnement (guess) | Termius sans compte / sans abonnement (FAQ questions, guess); alternative à Termius gratuite et open source (guess); client SSH local-first (guess) |
| /fr/articles/free-rdp-client-mac | client RDP gratuit pour Mac (guess) | alternative à Windows App (guess); alternative à Microsoft Remote Desktop pour Mac (guess); client RDP open source pour Mac (FAQ question, guess); « Qu’est devenu Microsoft Remote Desktop pour Mac ? » (FAQ, guess) |
| /fr/articles/mobaxterm-alternative-windows | alternative à MobaXterm pour Windows (guess, after the English Search Console query) | alternative open source à MobaXterm; serveur X sous Windows (VcXsrv, WSLg) |
| /fr/articles/mobaxterm-professional-license-key | clé de licence MobaXterm Professional (guess) | clé MobaXterm; licence MobaXterm par utilisateur |
| /fr/articles/securecrt-free-license | licence SecureCRT gratuite (guess) | essai SecureCRT; clé SecureCRT sur GitHub; client SSH gratuit sur GitHub |

## To do with an account (owner)

- Google Keyword Planner: volumes for the primary phrases above, "client SSH" vs "logiciel SSH", "gratuit" vs "libre",
  "gestionnaire de connexions" vs "gestionnaire de sessions".
- After /fr/ is indexable: Search Console queries and impressions filtered by /fr/ after 30/60/90 days, compared
  with this table; Bing Webmaster Tools (the site already sends IndexNow).
