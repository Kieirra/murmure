# Beta Testing

Merci de participer au programme beta de Murmure ! Vos retours sont précieux pour fiabiliser l'application avant sa sortie officielle.

## Comment obtenir la beta

Téléchargez le fichier qui correspond à votre système :

- **Windows** : [Murmure_x64-setup.exe](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_x64-setup.exe) ou [Murmure_x64.msi](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_x64.msi)
- **macOS** : [Apple Silicon](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_aarch64_darwin.dmg) ou [Intel](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_x86_64_darwin.dmg)
- **Linux** : [.deb](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.deb) (Debian, Ubuntu), [.rpm](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.rpm) (Fedora), [AppImage](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.AppImage) ou [.pkg.tar.zst](https://github.com/Kieirra/murmure/releases/download/2.1.0/Murmure_amd64.pkg.tar.zst) (Arch, CachyOS)

Installez-le ensuite comme une version normale, voir le guide d'installation pour [Windows](getting-started/windows.md), [macOS](getting-started/macos.md) ou [Linux](getting-started/linux.md). Tous les fichiers sont aussi sur la [page de la pre-release 2.1.0](https://github.com/Kieirra/murmure/releases/tag/2.1.0).

## Plan de test

Faites ce que vous pouvez, même une seule case nous aide. Commencez par les quatre essentiels, ils prennent environ cinq minutes. Partagez ensuite vos retours dans la [conversation de la beta](https://github.com/Kieirra/murmure/discussions/529), même si tout fonctionne.

### Les essentiels

- [ ] Dictez quelques phrases comme d'habitude, et vérifiez que le texte arrive correctement et sans erreur. Arrêtez la dictée juste après votre dernier mot, et vérifiez que ce mot n'est pas coupé
- [ ] Windows, macOS et Linux X11 : dans Paramètres > Système, réglez **Mode d'enregistrement** sur **Hybride (maintenir ou appuyer)**. Maintenez le raccourci pour une courte dictée, puis appuyez brièvement pour démarrer une dictée et appuyez à nouveau pour l'arrêter
- [ ] Dans Paramètres > Système, essayez chaque **Thème** (Système, Sombre, Clair), et dites-nous si quelque chose est difficile à lire
- [ ] Si vous avez mis à jour depuis une ancienne version, vérifiez que vos réglages, raccourcis et votre dictionnaire sont toujours là

### Si vous avez plus de temps

- [ ] Dans Paramètres > Système, réglez **Envoi automatique après la dictée** sur **Entrée**, dictez dans une app de messagerie, et vérifiez que le message est envoyé
- [ ] Si vous parlez allemand, espagnol, italien, portugais ou polonais, passez l'interface dans cette langue dans Paramètres > Système, et dites-nous ce qui sonne faux
- [ ] Coupez votre micro, lancez une dictée, et vérifiez que l'overlay affiche **Micro muet ou bloqué**
- [ ] Si vous utilisez le Mode Prompt ou le Mode Commande, annulez une requête pendant qu'elle tourne, et vérifiez que rien n'est écrit ensuite et que la requête suivante fonctionne
- [ ] Si vous utilisez le Mode Prompt avec un serveur compatible OpenAI, essayez le nouveau réglage **Raisonnement**
- [ ] Si vous utilisez le Mode Vocal, mettez l'ordinateur en veille, réveillez-le, et vérifiez que le Mode Vocal écoute toujours. Désactivez-le ensuite avec son raccourci et vérifiez qu'il reste désactivé
- [ ] Si vous utilisez la baisse du volume, lancez de la musique, dictez, et vérifiez que le volume revient à la fin
- [ ] Si vous avez un Stream Deck ou un autre appareil avec les touches F21 à F24, utilisez une de ces touches comme raccourci

### Uniquement la ligne qui correspond à votre configuration

- [ ] Windows : si le Contrôle intelligent des applications (Smart App Control) est activé, installez la beta et vérifiez que Murmure démarre. `Get-AuthenticodeSignature "$env:LOCALAPPDATA\murmure\murmure.exe"` doit afficher `Valid` (installation avec le setup.exe)
- [ ] Windows : dictez dans une app lancée en administrateur, et vérifiez que l'overlay affiche **App admin, faites Ctrl+V** et que le texte est dans le presse-papiers
- [ ] Windows, ordinateur portable : lancez une dictée et parlez tout de suite, et vérifiez que les premiers mots sont là
- [ ] macOS : avec une disposition Dvorak, Bépo ou autre, vérifiez que copier et coller utilisent la bonne touche
- [ ] macOS avec un écran externe : dictez avec le curseur sur chaque écran, et vérifiez que l'overlay s'affiche sur l'écran du curseur
- [ ] Linux Wayland : vérifiez que les boutons réduire, agrandir et fermer de la fenêtre fonctionnent
- [ ] Linux : changez un réglage de l'icône de Murmure dans la barre système de votre bureau, redémarrez Murmure, et vérifiez que le réglage est conservé

## Signaler un bug

Pas besoin d'ouvrir une issue GitHub, répondez simplement dans la [conversation d'annonce de la beta](https://github.com/Kieirra/murmure/discussions/529). Dites-nous ce qui a cassé et sur quel OS, c'est déjà suffisant.

Si vous le pouvez, ajoutez les étapes pour le reproduire et le fichier de log (activez le mode debug dans Réglages > Système, puis reproduisez le bug).

Merci pour votre contribution !

## Nouveautés de la 2.1

### Nouveau

- Thème clair, et une option Système qui suit le thème de votre OS. Choisissez-le dans Paramètres > Système > **Thème**. L'overlay reste toujours sombre
- Nouveau mode d'enregistrement **Hybride**, le nouveau défaut sous Windows, macOS et Linux X11 : maintenez le raccourci pour parler, ou appuyez brièvement pour enregistrer sans garder la touche enfoncée
- Interface en allemand, espagnol, italien, portugais et polonais
- **Envoi automatique après la dictée** : Murmure peut appuyer sur Entrée ou Ctrl+Entrée juste après l'insertion du texte
- **Vérifier les mises à jour au lancement** peut être désactivé
- L'overlay prévient quand le micro n'envoie que du silence
- Mode Prompt : réglez le niveau de raisonnement envoyé à un serveur compatible OpenAI, merci à @DeLuke84
- Les touches F21 à F24 peuvent être utilisées dans les raccourcis

### Corrections

- La dernière syllabe n'est plus coupée à la fin d'une dictée
- Annuler le Mode Prompt ou le Mode Commande arrête maintenant la requête, et son résultat n'est plus écrit après coup
- Les règles intelligentes ne remplacent que des mots entiers, une règle ne modifie plus le milieu d'un mot plus long
- Une transcription qui ne contient que de la ponctuation n'est plus collée
- Le volume des apps dont le son s'est arrêté pendant la dictée est rétabli, ainsi que la bonne sortie audio sous Windows et macOS
- Les boutons de l'overlay et les erreurs de micro sont traduits
- Le Mode Vocal continue d'écouter après la sortie de veille, et son raccourci le garde bien désactivé
- Les statistiques mensuelles repartent à zéro au mois calendaire

### Windows

- Le murmure.exe installé par le setup.exe et le .msi est maintenant signé, il fonctionne donc avec le Contrôle intelligent des applications (Smart App Control)
- Murmure prévient quand Windows bloque le collage dans une app lancée en administrateur, et garde le texte dans le presse-papiers
- Les premiers mots ne sont plus perdus sur certains ordinateurs portables
- Le menu du navigateur et les raccourcis de rechargement et d'impression sont bloqués

### macOS

- Copier et coller utilisent la bonne touche avec les dispositions Dvorak, Bépo et autres
- L'overlay s'affiche sur l'écran du curseur avec les écrans Retina et externes
- Meilleur effort pour garder le texte du mode d'insertion Direct dans le bon ordre

### Linux

- Les boutons réduire, agrandir et fermer fonctionnent sous Wayland
- L'overlay d'enregistrement est entièrement dessiné avec WebKitGTK 2.54 et plus récent
- L'icône de la barre système a un identifiant stable, les bureaux retiennent donc ses réglages

### Divers

- ONNX Runtime 1.31 sur toutes les plateformes, et dépendances mises à jour avec des correctifs de sécurité
- Niveaux de log retravaillés
