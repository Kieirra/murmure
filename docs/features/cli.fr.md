# CLI

Murmure propose une interface en ligne de commande pour trois usages : contrôler l'instance en cours via des commandes one-shot (utiles pour des Custom Shortcuts OS), importer des fichiers de configuration pour le déploiement ou le partage, et transcrire des fichiers audio.

## Commandes de contrôle

Ces commandes communiquent avec l'instance Murmure en cours d'exécution. Si Murmure n'est pas lancé, il démarre d'abord et la commande s'exécute une fois l'application prête. Seule exception, `--quit` ne fait rien si Murmure n'est pas lancé.

| Commande | Description |
| -------- | ----------- |
| `murmure --transcription` | Toggle la transcription standard ON/OFF |
| `murmure --transcription-command` | Toggle la transcription en mode Command |
| `murmure --paste-last` | Colle la dernière transcription, même quand Insertion automatique est désactivé |
| `murmure --cancel` | Annule l'enregistrement ou le traitement en cours et revient en idle |
| `murmure --voice-mode` | Toggle le Voice Mode ON/OFF |
| `murmure --quit` | Quitte complètement Murmure |
| `murmure --llm-mode 1` | Lance une transcription avec le prompt LLM 1 |
| `murmure --llm-mode 2` | Lance une transcription avec le prompt LLM 2 |
| `murmure --llm-mode 3` | Lance une transcription avec le prompt LLM 3 |
| `murmure --llm-mode 4` | Lance une transcription avec le prompt LLM 4 |
| `murmure --llm-transform 1` | Applique le prompt LLM 1 au texte sélectionné |
| `murmure --llm-transform 2` | Applique le prompt LLM 2 au texte sélectionné |
| `murmure --llm-transform 3` | Applique le prompt LLM 3 au texte sélectionné |
| `murmure --llm-transform 4` | Applique le prompt LLM 4 au texte sélectionné |

Ces commandes sont principalement utilisées sous Linux Wayland pour configurer des raccourcis personnalisés au niveau OS. Voir [Configurer les raccourcis sous Linux](../configure-shortcuts-on-linux.fr.md) pour les instructions par environnement de bureau.

### Démarrer masqué

Ajoutez `--hidden` pour lancer Murmure sans afficher la fenêtre principale. Utile quand une commande de contrôle démarre Murmure : l'application reste dans le tray au lieu d'ouvrir sa fenêtre.

```bash
murmure --transcription --hidden
```

`--hidden` s'applique aussi quand Murmure est déjà lancé. L'instance existante garde sa fenêtre masquée au lieu de la ramener au premier plan.

## Commande import

Depuis la version 1.8.0, Murmure peut importer des fichiers de configuration. Utile pour les administrateurs déployant Murmure sur plusieurs postes ou pour partager des paramètres.

### Utilisation

```bash
murmure import <FICHIER> [OPTIONS]
```

### Commandes

| Commande                                      | Description                             |
| --------------------------------------------- | --------------------------------------- |
| `murmure --help`                              | Afficher l'aide                         |
| `murmure --version`                           | Afficher la version                     |
| `murmure import <FICHIER>`                    | Importer un fichier .murmure            |
| `murmure import <FICHIER> --strategy replace` | Remplacer tous les paramètres (défaut)  |
| `murmure import <FICHIER> --strategy merge`   | Fusionner avec les paramètres existants |

### Stratégies d'import

- **replace** (defaut) - Ecrase tous les parametres existants
- **merge** - Conserve les parametres existants et ajoute les nouveaux

### Chemins par OS

=== "Linux"

    ```bash
    murmure import config.murmure
    murmure import config.murmure --strategy merge
    ```

=== "macOS"

    ```bash
    /Applications/murmure.app/Contents/MacOS/murmure import config.murmure
    ```

=== "Windows"

    ```powershell
    murmure.exe import config.murmure
    ```

![Import / Export](../assets/settings-import-export.png)

### Le format .murmure

Le fichier `.murmure` est un JSON avec la structure suivante :

```json
{
  "version": 1,
  "settings": { ... },
  "shortcuts": { ... },
  "formatting_rules": { ... },
  "llm_connect": { ... },
  "dictionary": { ... }
}
```

Chaque section est optionnelle.

### Cas d'usage

#### Déploiement IT en masse

Combinaison avec l'installation silencieuse MSI :

```powershell
msiexec /package Murmure_x64.msi /quiet
murmure.exe import config-entreprise.murmure
```

#### Partage de paramètres

Exportez vos parametres, partagez le fichier `.murmure`, et le destinataire l'importe :

```bash
murmure import parametres-collegue.murmure --strategy merge
```

### Notes

- Les operations CLI sont rapides - detection precoce sans initialisation complete
- Si Murmure est deja lance, l'import declenche un rechargement a chaud
- Le format et la version sont valides avant application

## Commande transcribe

`murmure transcribe` transcrit un fichier WAV, affiche le texte sur stdout, puis se termine.

### Utilisation

```bash
murmure transcribe <FICHIER> [OPTIONS]
```

| Argument | Description |
| -------- | ----------- |
| `<FICHIER>` | Chemin du fichier WAV à transcrire |

| Option | Description |
| ------ | ----------- |
| `-v`, `--verbose` | Affiche les logs complets sur stderr (erreurs seulement par défaut) |
| `--no-dictionary` | Désactive le boosting et la post-correction floue (référence) |
| `--dictionary-file <F>` | Charge le dictionnaire depuis un fichier (un mot par ligne) |

### Exemple

```bash
murmure transcribe note-reunion.wav > note-reunion.txt
```
