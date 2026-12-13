---
title: O que os usuários pediram desde a 0.1.2 e o que fizemos
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: Desde a 0.1.2 vocês pediram fontes, texto mais nítido, zoom e VNC. Veja o que está no main para a 0.1.3, em andamento, planejado e ainda não testado.
source: 1c1e1c1ff400
---

A [0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) saiu em 12 de dezembro. Desde então vocês continuaram escrevendo no GitHub e no Habr. Obrigado. Este é o estado de cada pedido em 13 de dezembro de 2026. **A 0.1.3 ainda não foi lançada.** Tudo em “Novidades” está só no `main`.

## Novidades

- **Fonte, tamanho e cores do terminal** ([#225](https://github.com/adramelech/MyXterm/issues/225), parte de fontes de [#212](https://github.com/adramelech/MyXterm/issues/212), [PR #276](https://github.com/adramelech/MyXterm/pull/276)). Configurações > Terminal tem um seletor de fonte, um tamanho de fonte padrão e um esquema de cores que não segue mais o tema do app: Automático, Night, Day, Night HC e dois novos, Slate e Sand.
- **Zoom com Ctrl e a roda do mouse** ([#278](https://github.com/adramelech/MyXterm/issues/278), [PR #283](https://github.com/adramelech/MyXterm/pull/283)) em todos os sistemas.
- **A busca por atualizações vem ativada** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). Os metadados são assinados, nada identifica você e dá para desativar. Uma atualização nunca reinicia o app com sessões ativas.
- **VNC em uma aba do MyXterm, também por um túnel SSH** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). Área de transferência e senha salva para VNC ainda virão.

## Corrigido

- **Texto mais nítido no Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277), [PR #283](https://github.com/adramelech/MyXterm/pull/283)). Com a suavização de fontes desligada, o texto ficava borrado. Agora é desenhado sem desfoque, e as células do terminal caem em pixels inteiros em todos os sistemas. Também só no `main`.

## Em andamento

As correções estão escritas; os pull requests estão abertos e sendo testados.

- A janela não podia ser movida com a barra de comandos oculta ([PR #284](https://github.com/adramelech/MyXterm/pull/284), relatado no Habr).
- No Windows 10 1809, a janela não podia ser arrastada e perdia o foco ([#287](https://github.com/adramelech/MyXterm/issues/287), [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- Selecionar texto maior que uma tela e estender a seleção com Shift+clique ([#275](https://github.com/adramelech/MyXterm/issues/275), [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- Nomes de usuário SSH com arroba, como `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- O Files lembra a visualização em lista ou grade, e o painel SFTP deixa de reabrir toda vez ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- Uma opção para Ctrl+PgUp e Ctrl+PgDn chegarem ao vim em vez de trocar de aba ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## Planejado

Ainda sem datas. Veja o [roadmap](/roadmap).

- Passos após o login SSH: virar root com `su -` ou `sudo -i`, com a senha vinda do chaveiro do sistema e nunca no arquivo de sessões ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- Keep-alive do RDP para a máquina remota não bloquear por inatividade ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- Editar um arquivo remoto do painel Files em um editor externo ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- Abrir uma conexão em uma nova aba com o clique do meio ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- Uma paleta ANSI ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- Ordem manual das sessões ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- Uma opção para pular a confirmação ao fechar ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- O conteúdo da área de transferência antes de colar várias linhas ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- Arrastar uma aba para a atual para ver as duas lado a lado, como no Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- Registrar todos os comandos ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- Remapeamento completo de teclas nas Configurações ([#201](https://github.com/adramelech/MyXterm/issues/201)).

Os apps para iOS e Android virão depois que o app de desktop estiver estável e completo.

## Aguardando retorno

Três correções da 0.1.2 precisam de uma palavra de quem as relatou: login SSH com senha ([#208](https://github.com/adramelech/MyXterm/issues/208)), travamentos da porta COM ([#217](https://github.com/adramelech/MyXterm/issues/217)) e a janela em telas pequenas ([#221](https://github.com/adramelech/MyXterm/issues/221)). Funciona agora com a 0.1.2? Um comentário curto na issue basta.

## Ainda não testado

A maioria dos itens da 0.1.3 só tem testes automáticos. Antes do lançamento, testamos à mão no Windows e no Linux. Até lá, considere-os não testados.

## Fale com a gente

Algo errado ou faltando? [Abra uma issue](https://github.com/adramelech/MyXterm/issues) ou inicie uma [discussão no GitHub](https://github.com/adramelech/MyXterm/discussions). Costumamos corrigir em horas ou poucos dias.
