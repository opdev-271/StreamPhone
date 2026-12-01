# StreamPhone : quand quelque chose ne marche pas

[English](TROUBLESHOOTING.md) · [Čeština](TROUBLESHOOTING.cs.md) · [Slovenčina](TROUBLESHOOTING.sk.md) · [Deutsch](TROUBLESHOOTING.de.md) · [Polski](TROUBLESHOOTING.pl.md) · [Español](TROUBLESHOOTING.es.md) · **Français**

Trouvez votre problème ci-dessous et essayez les étapes une par une ; les deux premières règlent la plupart des cas. Si rien n’aide, remplissez le rapport à la fin (ou la feuille de `StreamPhone-problem-report.xlsx`) et envoyez-le.

## D’abord, vérifiez vite

- [ ] StreamPhone tourne sur l’ordinateur (son icône est dans la zone de notification ou la barre des menus).
- [ ] Le téléphone et l’ordinateur sont reliés au même routeur, et le téléphone n’est pas sur un Wi-Fi invité.
- [ ] Dans l’application de l’ordinateur, onglet **Connexion**, **Autoriser le Wi-Fi** est activé.
- [ ] Vous avez la dernière version sur l’ordinateur et le téléphone ([versions](https://github.com/opdev-271/StreamPhone/releases)).
- [ ] Fermer puis relancer StreamPhone sur les deux appareils n’a pas aidé.

## Problèmes fréquents

### 1. Le téléphone ne trouve pas l’ordinateur

1. Reprenez la vérification rapide ci-dessus, surtout le Wi-Fi invité : ces réseaux séparent les appareils exprès.
2. Si l’onglet **Connexion** indique que le pare-feu Windows bloque peut-être le téléphone, cliquez sur **Autoriser dans le pare-feu** et confirmez.
3. Si l’ordinateur est sur plusieurs réseaux (câble et Wi-Fi, VPN, machines virtuelles), choisissez une autre adresse dans **Réseau de l’ordinateur** ; elle doit commencer comme celle du téléphone.
4. Android 17 et plus : l’application doit pouvoir trouver les appareils à proximité (Paramètres → Applications → StreamPhone → Autorisations).
5. Mac : autorisez StreamPhone à trouver des appareils sur le réseau local (Réglages Système → Confidentialité et sécurité → Réseau local).
6. Toujours rien ? Dans l’application du téléphone, touchez **Saisir l’adresse** et recopiez l’adresse et le code de l’onglet **Connexion**.

### 2. Windows n’installe pas ou ne lance pas StreamPhone

1. « Windows a protégé votre ordinateur » : cliquez sur **Informations complémentaires** → **Exécuter quand même**.
2. « Le contrôle intelligent des applications a bloqué une application » : StreamPhone n’est pas encore signé. Voir *Smart App Control* dans le README : attendre une version signée, essayer une version plus ancienne ou (prudemment) désactiver Smart App Control.
3. Un antivirus peut aussi le bloquer ; autorisez-y StreamPhone.

### 3. Le code d’association ne marche pas

1. Un code sert une fois et pendant 10 minutes. Cliquez sur **Nouveau code** dans l’onglet **Connexion** et utilisez le nouveau.
2. Après huit essais faux, le code est remplacé ; utilisez le nouveau affiché sur l’ordinateur.
3. Saisissez-le tel quel ; majuscules et minuscules sont égales.

### 4. Aucune question n’apparaît sur l’ordinateur quand le téléphone veut se connecter

1. Elle peut être derrière d’autres fenêtres ; regardez la barre des tâches ou le Dock.
2. Une seule question s’affiche à la fois. Après **Non**, le même téléphone doit attendre une minute avant de redemander.
3. Sur Mac, la question se ferme seule au bout de 90 secondes, comme un non.

### 5. Le téléphone se connecte mais les boutons ne font rien

1. Un bouton qui lance un programme a besoin du bon chemin sur votre ordinateur ; modifiez-le dans l’onglet **Boutons**.
2. Les raccourcis clavier vont à la fenêtre au premier plan ; cliquez d’abord dans le programme.
3. Certains programmes lancés en administrateur ignorent les touches envoyées par un programme normal.
4. Mac : autorisez StreamPhone dans Réglages Système → Confidentialité et sécurité → **Accessibilité**, et **Automatisation** pour Spotify et Musique.

### 6. La connexion par câble ne marche pas

1. Activez le **Débogage USB** sur le téléphone (Options pour les développeurs) et confirmez « Autoriser le débogage USB » après branchement.
2. L’ordinateur a besoin d’`adb` (Android platform-tools) ; placez `adb.exe` et ses deux bibliothèques dans le dossier où StreamPhone est installé.
3. Essayez un autre câble ou port : certains câbles ne font que charger.
4. Le Wi-Fi n’a besoin de rien de tout cela et c’est la voie recommandée.

### 7. Le widget du lecteur n’affiche rien

1. Windows : le lecteur doit se signaler aux contrôles multimédias de Windows (Spotify, les navigateurs et la plupart des lecteurs le font).
2. Mac : seuls Spotify et Musique sont pris en charge.
3. Lancez d’abord une lecture ; le widget n’affiche que ce qui joue ou est en pause.

### 8. L’écran du téléphone s’éteint

1. L’application Android garde l’écran allumé toute seule.
2. Dans un navigateur, touchez la page une fois après le chargement ; s’il s’éteint encore, activez *Options pour les développeurs → Rester activé* (Android) ou réglez *Verrouillage auto → Jamais* (iPhone).

### 9. Discord n’affiche personne ou pas mes amis

1. Discord ne donne pas votre liste d’amis aux applications ; StreamPhone ne voit que les personnes des serveurs où se trouve votre propre bot, ou des serveurs avec le widget activé.
2. État du bot « Intents manquants » : activez *Presence Intent* et *Server Members Intent* dans le Developer Portal.
3. État du bot « Discord a refusé le jeton » : collez un nouveau jeton (Reset Token).
4. Écrivez les noms de vos amis comme Discord les affiche.

### 10. L’application du téléphone se ferme toute seule

1. Relancez-la : une ligne en bas indique pourquoi elle s’est fermée. Touchez-la pour copier les détails et collez-les dans le rapport.

### 11. La mise à jour échoue

1. Téléchargez l’installateur depuis la page de la version et lancez-le vous-même.
2. Si Windows bloque la nouvelle version (Smart App Control), gardez celle que vous avez.

### 12. Mauvaise langue

1. Dans l’application de l’ordinateur, choisissez la langue en haut à côté du nom. **Selon l’appareil** utilise la langue de chaque appareil.

## Rapport

Copiez, remplissez et envoyez. Les captures d’écran aident beaucoup.

```
Version de StreamPhone sur l’ordinateur: (onglet Connexion → Mises à jour → Version installée)
Version de StreamPhone sur le téléphone: (Android : Paramètres → Applications → StreamPhone)
Ordinateur: (Windows 10/11 ou macOS, et sa version)
Téléphone: (modèle et version d’Android, ou iPhone)
Connexion: (Wi-Fi / câble / navigateur)
Problème de la liste ci-dessus: 
Ce que vous avez fait: (étape par étape)
Ce qui s’est passé: (messages d’erreur exacts)
Ce que vous attendiez: 
Détails de la fermeture sur le téléphone: (si l’application s’est fermée seule)
```

## Où l’envoyer

Avec le formulaire en bas de la page StreamPhone : https://opdev.pages.dev/p/streamphone. Collez le rapport dans le message (ou joignez la feuille remplie) et ajoutez les captures ; une capture peut aussi être collée directement dans le message.

Ou ouvrez un nouveau ticket (issue) sur GitHub : https://github.com/opdev-271/StreamPhone/issues (joignez les captures et la feuille remplie).
