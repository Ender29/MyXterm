---
title: Ce que les utilisateurs ont demandé depuis 0.1.2 et ce que nous avons fait
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: Depuis 0.1.2, vous avez demandé des polices, un texte plus net, le zoom et VNC. Voici ce qui est dans main pour 0.1.3, en cours, prévu et non testé.
source: 1c1e1c1ff400
---

[0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) est sortie le 12 décembre. Depuis, vous avez continué à écrire sur GitHub et sur Habr. Merci. Voici où en est chaque demande le 13 décembre 2026. **0.1.3 n’est pas encore publiée.** Tout ce qui figure sous « Ajouté » n’est que dans `main`.

## Ajouté

- **Police, taille et couleurs du terminal** ([#225](https://github.com/adramelech/MyXterm/issues/225), partie polices de [#212](https://github.com/adramelech/MyXterm/issues/212), [PR #276](https://github.com/adramelech/MyXterm/pull/276)). Réglages > Terminal propose un sélecteur de police, une taille par défaut et un jeu de couleurs qui ne suit plus le thème de l’app : Automatique, Night, Day, Night HC et deux nouveaux, Slate et Sand.
- **Zoom avec Ctrl et la molette** ([#278](https://github.com/adramelech/MyXterm/issues/278), [PR #283](https://github.com/adramelech/MyXterm/pull/283)) sur tous les systèmes.
- **La recherche de mises à jour est activée par défaut** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). Les métadonnées sont signées, rien ne vous identifie et vous pouvez la désactiver. Une mise à jour ne redémarre jamais l’app tant que des sessions sont ouvertes.
- **VNC dans un onglet MyXterm, aussi à travers un tunnel SSH** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). Le presse-papiers et le mot de passe enregistré pour VNC viendront ensuite.

## Corrigé

- **Texte plus net sous Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277), [PR #283](https://github.com/adramelech/MyXterm/pull/283)). Avec le lissage des polices désactivé, le texte était flou. Il est maintenant dessiné sans flou, et les cellules du terminal tombent sur des pixels entiers sur tous les systèmes. Aussi seulement dans `main`.

## En cours

Les correctifs sont écrits ; les pull requests sont ouvertes et en cours de test.

- La fenêtre ne pouvait pas être déplacée quand la barre de commandes est masquée ([PR #284](https://github.com/adramelech/MyXterm/pull/284), signalé sur Habr).
- Sous Windows 10 1809, la fenêtre ne pouvait pas être déplacée et perdait le focus ([#287](https://github.com/adramelech/MyXterm/issues/287), [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- Sélectionner un texte plus long qu’un écran et étendre la sélection avec Maj+clic ([#275](https://github.com/adramelech/MyXterm/issues/275), [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- Noms d’utilisateur SSH avec une arobase, comme `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- Files retient l’affichage en liste ou en grille, et le panneau SFTP ne se rouvre plus à chaque fois ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- Un réglage pour que Ctrl+Page préc. et Ctrl+Page suiv. atteignent vim au lieu de changer d’onglet ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## Prévu

Sans dates pour l’instant. Voir la [feuille de route](/roadmap).

- Étapes après la connexion SSH : devenir root avec `su -` ou `sudo -i`, avec le mot de passe pris dans le trousseau du système et jamais dans le fichier des sessions ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- Keep-alive RDP pour que la machine distante ne se verrouille pas à l’inactivité ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- Modifier un fichier distant depuis le panneau Files dans un éditeur externe ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- Ouvrir une connexion dans un nouvel onglet par clic du milieu ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- Une palette ANSI ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- Un ordre manuel des sessions ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- Une option pour passer la confirmation de fermeture ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- Le contenu du presse-papiers affiché avant de coller plusieurs lignes ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- Glisser un onglet sur l’onglet courant pour voir les deux côte à côte, comme dans Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- Journaliser toutes les commandes ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- Réaffectation complète des touches dans les Réglages ([#201](https://github.com/adramelech/MyXterm/issues/201)).

Les apps iOS et Android viendront quand l’app de bureau sera stable et complète.

## On attend votre retour

Trois correctifs de 0.1.2 attendent un mot de ceux qui les ont signalés : connexion SSH par mot de passe ([#208](https://github.com/adramelech/MyXterm/issues/208)), blocages du port COM ([#217](https://github.com/adramelech/MyXterm/issues/217)) et la fenêtre sur petits écrans ([#221](https://github.com/adramelech/MyXterm/issues/221)). Cela fonctionne-t-il maintenant avec 0.1.2 ? Un court commentaire sur le ticket suffit.

## Pas encore testé

La plupart des points de 0.1.3 ne sont couverts que par des tests automatiques. Nous testons à la main sous Windows et Linux avant la sortie. D’ici là, considérez-les comme non testés.

## Dites-le-nous

Quelque chose ne va pas ou manque ? [Ouvrez un ticket](https://github.com/adramelech/MyXterm/issues) ou lancez une [discussion GitHub](https://github.com/adramelech/MyXterm/discussions). Nous corrigeons en général en quelques heures à quelques jours.
