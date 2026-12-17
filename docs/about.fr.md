# A propos de Murmure

## Ce qu'est Murmure

Murmure est une application de dictee gratuite et open source. Elle tourne entierement sur votre machine. Vous appuyez sur un raccourci, vous parlez, et le texte est insere dans l'application que vous utilisez.

## Modele de reconnaissance vocale

La transcription est faite par Parakeet ultra. C'est un modele ASR, une version de NVIDIA Parakeet TDT 0.6B v3 affinee par Moondream. Murmure embarque l'export int8 de @thiswillbeyourgithub. Le modele est publie sous licence CC BY 4.0.

Il tourne sur CPU. Aucun GPU n'est necessaire.

## Langues

Murmure supporte 25 langues europeennes. La langue est detectee automatiquement a partir de l'audio. Voir la liste complete dans [Transcription](features/transcription.md).

## Vie privee

- La transcription tourne toujours sur votre appareil.
- L'audio est supprime apres la transcription.
- Les 5 dernieres transcriptions sont gardees en RAM par defaut. Les enregistrer sur disque est une option, desactivee par defaut.
- Il n'y a ni compte ni telemetrie.
- Les transcriptions ne sont pas ecrites dans les logs, sauf au niveau de log Trace, que vous activez vous-meme.
- Prompt Mode est optionnel et desactive par defaut. Il envoie le texte uniquement au serveur Ollama ou compatible OpenAI que vous choisissez.

## Plateformes

Murmure est disponible sur Windows, macOS et Linux. Voir [Demarrage rapide](getting-started/windows.md).

## Extensions optionnelles

- [Prompt Mode](features/llm-connect.md) post-traite le texte avec un LLM local (Ollama) ou un serveur compatible OpenAI.
- [Voice Mode](features/voice-mode.md) lance Murmure avec votre voix.
- [Smart Speech Mic](features/smart-speech-mic.md) utilise votre telephone comme microphone.
- [Local API](features/api.md) permet a d'autres applications d'envoyer des fichiers audio a Murmure.
- [CLI](features/cli.md) controle Murmure en ligne de commande et transcrit des fichiers WAV.

## Qui l'utilise

Des particuliers, des developpeurs, des entreprises et des hopitaux.

## Deploiement

Sous Windows, Murmure peut etre installe en mode silencieux avec le paquet MSI. Sur toutes les plateformes, `murmure import` applique un fichier de configuration partage. Voir [CLI](features/cli.md).

## Ce que Murmure ne fait pas

- Transcription de reunions ou identification des locuteurs (diarization)
- Application mobile
- Version web
- Selecteur de langue

## Licence

Murmure est publie sous licence GNU AGPL v3. Il est gratuit et n'a pas de modele economique. Le modele de reconnaissance vocale est publie sous licence CC BY 4.0.
