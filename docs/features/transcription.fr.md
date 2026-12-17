# Transcription

La fonctionnalité principale de Murmure est la reconnaissance vocale locale, propulsée par le modèle ASR [Parakeet ultra](https://huggingface.co/moondream/parakeet-ultra), une version de [Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) de NVIDIA affinée par Moondream. Murmure embarque l'[export int8](https://huggingface.co/Olicorne/parakeet-tdt-0.6b-v3-ultra-onnx) de [@thiswillbeyourgithub](https://github.com/thiswillbeyourgithub). Ces modèles sont publiés sous licence [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Fonctionnement

1. Vous appuyez sur le raccourci d'enregistrement
2. L'audio est capture depuis votre microphone en WAV 16kHz mono
3. Le modele Parakeet transcrit l'audio localement
4. Le post-traitement est applique (dictionnaire, regles de formatage, LLM si active)
5. Le texte est insere dans l'application active

Tout est traite sur votre CPU - pas de GPU requis, pas d'internet necessaire.

## Detection de la langue

Parakeet detecte automatiquement la langue a partir de l'audio. Il n'y a pas de selecteur de langue.

**Langues supportees** : bulgare, croate, tcheque, danois, neerlandais, anglais, estonien, finnois, francais, allemand, grec, hongrois, italien, letton, lituanien, maltais, polonais, portugais, roumain, slovaque, slovene, espagnol, suedois, russe, ukrainien.

!!! note "La precision varie selon les langues"
    Le francais, l'anglais, l'allemand et le suedois fonctionnent tres bien. Le grec et certaines langues plus rares ont une precision inferieure.

## Limites d'enregistrement

- **Duree maximale** : Aucune. Les longues dictees sont decoupees aux pauses naturelles et transcrites morceau par morceau.
- **Duree minimale** : Les enregistrements tres courts (< 1 seconde) peuvent echouer

## Conseils pour une meilleure transcription

### La qualite du microphone est determinante

Le facteur le plus important est votre microphone. Un microphone de mauvaise qualite avec du bruit de fond entrainera :

- Des mots manquants ou deformes

**Testez votre microphone** : Enregistrez-vous avec une autre application (Audacity, l'enregistreur de votre OS) et reecoutez. Si c'est bruite ou etouffe, Murmure aura du mal aussi. Voir [Depannage transcription](../troubleshooting/transcription.md) pour un guide de diagnostic.

### Bonnes pratiques

- Parlez a un rythme naturel
- Gardez une distance constante avec le microphone
- Minimisez le bruit de fond
- Utilisez un microphone dedie plutot que celui integre a votre ordinateur
- Pour les longues dictees, marquez une pause entre les phrases

## Overlay d'enregistrement

Pendant l'enregistrement, Murmure affiche un petit overlay. Configurez-le dans Parametres > Systeme :

- **Toujours** : L'overlay est toujours visible
- **Enregistrement** : L'overlay n'apparait que pendant l'enregistrement
- **Jamais** : Pas d'overlay

## Historique

Murmure conserve vos 5 dernieres transcriptions dans la barre laterale. Cliquez sur une entree pour la copier. L'historique affiche aussi :

- Mots par minute
- Total de mots transcrits
- Economies de donnees estimees vs les services cloud
