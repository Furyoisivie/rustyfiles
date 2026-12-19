> [!IMPORTANT]
> **Fork non officiel.** Ce dépôt est une copie modifiée de [rustyfiles](https://github.com/gelenmedya/rustyfiles), créé par
> Özer Güzel ([gelenmedya](https://github.com/gelenmedya)). Je ne suis pas l'auteur du projet, et il n'a ni relu ni validé ces
> modifications. Il n'y a rien à télécharger ici : pour utiliser rustyfiles, passez par le
> [projet officiel](https://github.com/gelenmedya/rustyfiles).

# Ce que je fais dans ce fork

**Mon apport sous Windows : trois corrections, deux pour le Dock et une pour les Paramètres, un aperçu 3D des fichiers STL et OBJ, et des icônes de dossiers au style de rustyfiles.** Tout le reste du programme vient du projet d'origine.

rustyfiles est un explorateur de fichiers écrit en Rust. Sous Windows, il peut aussi remplacer le bureau et la barre des tâches.
C'est comme ça que je l'utilise, et j'y ai rencontré des blocages : sur un PC portable, le Dock et Win+Tab ne répondent plus pendant
une à deux minutes. Je cherche d'où ça vient, je corrige ce que je trouve en chemin, et je publie le résultat ici.

## Ce que j'ai modifié

| Modification | Avant | Maintenant |
|---|---|---|
| Passage d'une fenêtre au premier plan | Le Dock attendait le programme aussi longtemps qu'il ne répondait pas | Il n'attend plus qu'environ 0,4 s |
| Appli lente restaurée depuis le Dock (effet de bord de la modification précédente) | Elle restait coincée dans son menu, 7 essais sur 8 | 0 essai sur 8 |
| Réglage « gestionnaire de fichiers par défaut » | Il semblait activé même si une autre copie de rustyfiles ouvrait les dossiers | L'autre copie est affichée, avec un bouton pour prendre sa place |
| Aperçu d'un fichier STL ou OBJ avec Espace | Le texte ou les octets du fichier | La pièce en 3D, à tourner, zoomer et déplacer, avec ses dimensions |
| Icône des dossiers (réglage désactivé par défaut) | Le dossier jaune de Windows | Le contour orangé de rustyfiles, avec l'image d'un fichier du dossier à l'intérieur |

Les modifications sont dans la branche `correctifs`, un commit par sujet. Elles partent de la version 1.3.1
([`3334262b`](https://github.com/gelenmedya/rustyfiles/commit/3334262b)).

## Où j'en suis

- **Rien ne prouve encore que le blocage du portable est réglé.** Le test sur cette machine reste à faire.
- J'utilise les trois corrections sur mon PC fixe sous Windows 11. Le blocage ne s'y est jamais produit, et leurs essais dans le
  tableau viennent de là (faits avec une version un peu plus ancienne, la 1.3.1-beta.1).
- Les icônes de dossiers y sont installées depuis le 19 décembre 2026. Leur réglage se trouve dans Paramètres › Fichiers › Affichage,
  avec un texte en anglais pour l'instant. Pas d'essai sous Windows 10.
- L'aperçu 3D a été essayé dans une copie à part sous Windows 11, pas encore au quotidien. Il ne lit pas les fichiers STEP.
- Si les corrections tiennent, je les proposerai au projet d'origine.

Une partie du code a été écrite avec l'aide d'IA (ChatGPT, puis Claude).

## Licence et crédits

- rustyfiles est sous licence MIT, © 2026 Özer Güzel. Le fichier [LICENSE](LICENSE) est conservé tel quel.
- Mes modifications sont publiées sous la même licence.
- L'aperçu 3D part du brouillon de [throb](https://github.com/throb), la
  [pull request 3131](https://github.com/gelenmedya/rustyfiles/pull/3131) du projet d'origine, en grande partie réécrit depuis.
- Les composants tiers gardent leur propre licence, dont GPUI, de Zed (Apache-2.0).
- Le nom, le logo et le site rustyfiles restent ceux du projet d'origine.

**In English:** this is an unofficial fork of [rustyfiles](https://github.com/gelenmedya/rustyfiles) by Özer Güzel. I use it to look
into freezes of the Dock when rustyfiles replaces the Windows shell, and to publish the fixes I find on the way, along with a 3D
preview of STL and OBJ files and folder icons in rustyfiles' own style. It is not endorsed by the author, and there is nothing to download here.

---

*La suite est le README du projet d'origine, traduit en français : « je » et « nous » y désignent son auteur, et « ce dépôt » le dépôt
officiel. L'original en anglais est [README.en.md](README.en.md).*

<p align="center">
  <a href="README.en.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Français</b> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<img alt="rustyfiles : un gestionnaire de fichiers pour Windows et macOS qui ne se bloque jamais. Écrit en Rust. Représenté par une fenêtre rustyfiles affichant un dossier de 100,000 fichiers, ouvert en 105 ms" src="docs/readme/cover.png" width="100%">

<p align="center">
  <b>Un gestionnaire de fichiers qui n'attend jamais le disque.</b><br>
  Onglets, double volet, archives qui s'ouvrent comme des dossiers et un aperçu avec <kbd>Space</kbd>.<br>
  Écrit de zéro en Rust, pour Windows et désormais pour macOS.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.1 s</h3>pour ouvrir un dossier de 100,000 fichiers<br><sub>Explorateur de fichiers : 1.15 s</sub></td>
    <td align="center" width="25%"><h3>17×</h3>plus rapide pour copier 10,000 petits fichiers<br><sub>1.0 s, Explorateur de fichiers : 17 s</sub></td>
    <td align="center" width="25%"><h3>0.02 s</h3>pour envoyer 20,000 fichiers à la Corbeille<br><sub>Moteur de Windows : 2.3 s</sub></td>
    <td align="center" width="25%"><h3>10×</h3>plus rapide pour le RAR que l'UnRAR officiel<br><sub>notre propre moteur, rarchive</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest"><img alt="Dernière version" src="https://img.shields.io/github/v/release/gelenmedya/rustyfiles?label=download&labelColor=232326&color=ff6a1a"></a>
  <a href="https://github.com/gelenmedya/rustyfiles/releases"><img alt="Téléchargements" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fgelenmedya%2Frustyfiles%2Fbadges%2Fdownloads.json"></a>
  <img alt="Windows 11, x64 et ARM64" src="https://img.shields.io/badge/Windows_11-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="macOS 26 sur Apple silicon et Intel, bêta" src="https://img.shields.io/badge/macOS_26-Apple_silicon_and_Intel_(beta)-3d3d44?labelColor=232326">
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest"><img alt="Chaque version est analysée sur VirusTotal : les liens vers les rapports sont à la fin de ses notes de version" src="https://img.shields.io/badge/VirusTotal-every_release_scanned-3d3d44?labelColor=232326"></a>
  <a href="LICENSE"><img alt="Licence MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-win-Setup.exe"><img alt="Télécharger pour Windows" src="https://img.shields.io/badge/Download_for_Windows-FF6A1A?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-mac.dmg"><img alt="Télécharger pour macOS (bêta)" src="https://img.shields.io/badge/Download_for_macOS_(beta)-232326?style=for-the-badge&logo=apple&logoColor=white"></a>
  <a href="https://sourceforge.net/projects/rustyfiles/"><img alt="Télécharger depuis SourceForge" src="https://img.shields.io/badge/SourceForge-232326?style=for-the-badge&logo=sourceforge&logoColor=white"></a>
  <br>
  <a href="https://rustyfiles.com"><img alt="Site web" src="https://img.shields.io/badge/rustyfiles.com-232326?style=flat-square&logo=googlechrome&logoColor=white"></a>
  <a href="https://discord.gg/rustyfiles"><img alt="Rejoindre le Discord" src="https://img.shields.io/badge/Discord-5865F2?style=flat-square&logo=discord&logoColor=white"></a>
  <a href="https://github.com/sponsors/gelenmedya"><img alt="Sponsoriser sur GitHub" src="https://img.shields.io/badge/Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white"></a>
  <a href="https://www.buymeacoffee.com/ozerguzel"><img alt="Offrez-moi un café" src="https://img.shields.io/badge/Buy_me_a_coffee-FFDD00?style=flat-square&logo=buymeacoffee&logoColor=black"></a>
  <br>
  <sub>Développé par une seule personne. Si rustyfiles devient votre gestionnaire de fichiers au quotidien, pensez à le soutenir.</sub>
</p>

> [!WARNING]
> **Microsoft Defender et quelques autres antivirus peuvent signaler le téléchargement comme un cheval de Troie (par exemple
> "Trojan:Win32/Wacatac.B!ml"). C'est un faux positif.** Il s'agit d'une estimation par apprentissage automatique concernant le petit
> lanceur que l'installateur (Velopack) place à côté de l'application. Depuis la 1.1.6, ce lanceur est le nôtre, compilé à partir de ce
> dépôt (`crates/rf-launcher`), dans l'installateur, dans le zip portable et dans chaque copie mise à jour. Nous attendons toujours un
> certificat de signature de code de SignPath Foundation pour signer chaque version. Les fichiers ont été signalés à Microsoft. Détails
> et suivi dans [#1200](https://github.com/gelenmedya/rustyfiles/issues/1200). Si Defender ou votre navigateur supprime le téléchargement, essayez le [miroir SourceForge](https://sourceforge.net/projects/rustyfiles/) : plusieurs personnes rapportent que la même version s'y télécharge sans l'avertissement.

> [!IMPORTANT]
> **Téléchargez rustyfiles uniquement depuis les [Releases](https://github.com/gelenmedya/rustyfiles/releases) de ce dépôt, depuis
> [rustyfiles.com](https://rustyfiles.com) (qui renvoie ici), depuis son [bucket Scoop](https://github.com/gelenmedya/scoop-rustyfiles) ou depuis son [miroir SourceForge](https://sourceforge.net/projects/rustyfiles/).**
> Les copies installées se mettent à jour elles-mêmes depuis les Releases. Les sites comme rustyfiles.org et les copies de ce dépôt sous
> d'autres comptes ne sont pas à moi, et le téléchargement que proposait rustyfiles.org n'était pas notre fichier. Personne de rustyfiles
> ne vous demandera de coller une commande dans PowerShell ou dans la boîte Exécuter pour l'installer ou le réparer : un commentaire ou
> un message qui le fait est un logiciel malveillant. GitHub affiche le SHA-256 de chaque fichier de version à côté de lui, et les notes
> de chaque version se terminent par ses analyses VirusTotal.

<p align="center">
  <a href="https://trendshift.io/repositories/346358?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-346358"><img alt="rustyfiles sur Trendshift : dépôt du jour" src="https://trendshift.io/api/badge/trendshift/repositories/346358/daily" width="250" height="55"></a>
  <a href="https://trendshift.io/repositories/346358?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-346358"><img alt="rustyfiles sur Trendshift : dépôt Rust du jour" src="https://trendshift.io/api/badge/trendshift/repositories/346358/daily?language=Rust" width="250" height="55"></a>
</p>

<table>
  <tr>
    <td width="33%" valign="top">
      <b>N'attend jamais le disque</b><br>
      Le listage, les icônes, les miniatures, le menu contextuel et chaque copie s'exécutent hors du thread de la fenêtre.
      Un partage réseau lent ou un dossier de 100,000 fichiers ne peut pas la figer.
    </td>
    <td width="33%" valign="top">
      <b>Le travail de l'Explorateur, fait plus vite</b><br>
      Onglets, double volet, archives comme dossiers, un index des noms pour une recherche instantanée, renommage en masse, annulation,
      et son propre moteur de copie : 17 fois plus rapide que l'Explorateur de fichiers sur les petits fichiers.
    </td>
    <td width="33%" valign="top">
      <b>Gratuit et à vous</b><br>
      Aucun compte, aucune publicité, rien n'est envoyé nulle part. Sous licence MIT, chaque ligne est ici, à lire.
      Les mises à jour s'installent discrètement en arrière-plan.
    </td>
  </tr>
</table>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/projects-dark.png">
  <img alt="rustyfiles affichant un dossier Projects en vue détaillée, avec des onglets, une barre de chemin et des dossiers épinglés dans la barre latérale ; la fenêtre est du verre posé sur le fond d'écran du bureau" src="docs/readme/projects-light.png" width="100%">
</picture>

<sub>Windows, avec le fond expérimental HyperGlass (Paramètres › Apparence). Par défaut, c'est Mica, comme dans l'Explorateur.</sub>

## À quelle vitesse

<img alt="Ouverture de dossiers : rustyfiles face à l'Explorateur de fichiers, Files, Arke et Sigma" src="docs/readme/compare-speed.png" width="100%">

Un dossier de 100,000 fichiers s'ouvre en 101 ms quand rustyfiles tourne en arrière-plan (Paramètres › Avancé), et en 237 ms
à partir d'un démarrage à froid de l'application ; l'Explorateur de fichiers met 1.15 s. rustyfiles a été le plus rapide de tous les
gestionnaires de fichiers que nous avons mesurés, Arke compris, sur chaque dossier, à froid comme en arrière-plan. Les chiffres viennent
du test de vitesse intégré à l'application, Paramètres › Test de vitesse, pour que vous puissiez les vérifier sur votre propre PC.

<details>
<summary><b>Chaque mesure, et la manière dont elle a été prise</b></summary>

#### Ouverture d'un dossier

Temps entre le lancement de l'application et le moment où la liste du dossier ne bouge plus, dans une nouvelle fenêtre. Médiane de trois
essais après un essai de chauffe ; le dossier et les programmes sont déjà dans le cache de fichiers de Windows pour chaque application.
« En arrière-plan » : le processus de l'application tournait déjà, comme le gardent par défaut rustyfiles, Arke et Files (rustyfiles :
Paramètres › Avancé › Continuer à s'exécuter en arrière-plan à la fermeture de la fenêtre). « À froid » : aucun processus de
l'application ne tournait.

| Dossier | rustyfiles, en arrière-plan | rustyfiles, à froid | Explorateur de fichiers | [Files](https://files.community) (en arrière-plan) | [Arke](https://github.com/Koimsurai/Arke), en arrière-plan | Arke, à froid | [Explorer++](https://explorerplusplus.com) | [Double Commander](https://doublecmd.sourceforge.io) |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Dossier vide | **52 ms** | 180 ms | 972 ms | 700 ms | 74 ms | 291 ms | 494 ms | 544 ms |
| 1,000 fichiers | **52 ms** | 195 ms | 1,147 ms | 1,489 ms | 78 ms | 300 ms | 824 ms | 590 ms |
| 10,000 fichiers | **55 ms** | 216 ms | 1,088 ms | 1,707 ms | 84 ms | 313 ms | 1,986 ms | 589 ms |
| 100,000 fichiers | **101 ms** | 237 ms | 1,148 ms | 3,962 ms | 111 ms | 362 ms | 14,913 ms | 1,395 ms |
| 2,000 images | **49 ms** | 191 ms | 1,152 ms | 1,401 ms | 51 ms | 302 ms | 839 ms | 548 ms |
| Mémoire après le listage de 100,000 fichiers | 52 MB | 63 MB | 87 MB | 278 MB | 73 MB | 66 MB | 226 MB | 140 MB |

[Sigma File Manager](https://github.com/aleksey-hoffman/sigma-file-manager) démarre en 346 ms ; on ne peut pas lui dire quel dossier ouvrir,
il n'a donc pas de ligne à lui. Mesuré sur une seule machine (Ryzen 7 9800X3D, 32 GB, SSD NVMe, Windows 11) : rustyfiles 1.1.5, Files 4.3 et
Arke 0.12 le 2026-12-08 ; l'Explorateur de fichiers (sauf le dossier vide), Explorer++ et Double Commander le 2026-12-02. La mémoire est la
plage de travail privée du processus de la fenêtre elle-même (le chiffre du Gestionnaire des tâches) ; pour les applications à plusieurs
processus, seul celui-là est compté.

#### Un dossier de 100,000 fichiers qui change sans cesse

Le dossier est ouvert, un fichier est sélectionné, puis environ 1,000 fichiers sont renommés par seconde en arrière-plan
pendant 5 secondes :

| | |
|---|--:|
| Du lancement au dossier listé (100,001 fichiers) | 315 ms |
| La liste suit les changements | toutes les ~750 ms |
| Relecture du dossier (thread d'arrière-plan) | ~70 ms |
| Travail sur le thread de l'interface par mise à jour | 7–8 ms |
| Sélection et curseur | restent sur le fichier sélectionné |

Temps des images pendant que ce même dossier défile vers le bas puis vers le haut pendant 7.7 s, la sélection (et donc le
volet d'aperçu) se déplaçant toutes les demi-secondes, et environ 680 fichiers par seconde étant renommés en arrière-plan, sur un
écran à 200 Hz :

| | médiane | p95 | p99 | pire |
|---|--:|--:|--:|--:|
| Coût d'une image sur le thread de l'interface | 2.1 ms | 4.6 ms | 7.9 ms | 16.8 ms |
| Temps entre deux images | 3.3 ms | 5.3 ms | 9.9 ms | 17.3 ms |

2,182 images en 7.7 s ; un seul intervalle plus long qu'une image à 60 Hz. Mesurez-le vous-même avec
`RUSTYFILES_TRACE_LIVE=1` et `RUST_LOG=warn,rf_app=info`, et journalisez les images avec
`GPUI_FRAME_LOG=frames.tsv`.

#### Nouvel onglet dans une fenêtre ouverte

| Dossier | Temps jusqu'à une liste stable |
|---|--:|
| 1,000 fichiers | ~48 ms |
| 10,000 fichiers | ~46 ms |
| 100,000 fichiers | ~129 ms |

Chaque onglet supplémentaire coûte environ 3 MB de mémoire (1 onglet : ~32 MB, 25 onglets : ~103 MB).

#### Recherche par nom de fichier

rustyfiles tient un index des noms des lecteurs locaux et s'en sert pour répondre aux recherches. Recherche de « rapor » dans tous
les sous-dossiers d'un dossier utilisateur contenant 3.6 millions de fichiers et de dossiers, chronométrée jusqu'à ce que les
résultats à l'écran cessent de changer :

| | Temps |
|---|--:|
| rustyfiles 0.4 | **0.38 s** |
| Explorateur de fichiers | 1.8 s (son meilleur temps sur 4 essais ; les autres ont pris 11–32 s) |

L'index ne stocke qu'une fois chaque nom différent : un lecteur de 4.8 millions d'entrées mais de seulement 490 mille noms différents
occupe 61 MB. Un surveillant de dossiers le tient à jour tant que rustyfiles tourne ; entre deux lancements, le journal des modifications
de NTFS (lu sans droits d'administrateur) indique quels dossiers ont changé, si bien qu'un démarrage ne reliste que ceux-là :
0.2 s pour C: ici, là où un parcours prend 30 s. Les données d'application, les caches, `node_modules` et `.git` sont exclus ; une
recherche lancée à l'intérieur de l'un d'eux parcourt le disque :

| `*.dll` sous `C:\Windows` (342,492 éléments, 116,851 dossiers, cache chaud) | Temps |
|---|--:|
| rustyfiles | **7.8 s** |
| `dir /s /b` | 53 s |
| PowerShell `Get-ChildItem -Recurse` | 105 s |

Elle cherche sur six threads à priorité d'arrière-plan, pour que le reste de la machine reste réactif, et ne suit pas les jonctions,
ce qui explique qu'elle trouve 454 doublons de moins.

#### Aperçu avec Space (DirectLook)

| Fichier | Contenu prêt, à partir de l'appui sur la touche |
|---|--:|
| JPEG, 3840 × 2160 | 24–86 ms |
| Code source, avec coloration syntaxique | 23–44 ms |
| Archive 7z (contenu listé) | 19–31 ms |
| MP3 (balises, paroles) | 27–32 ms |
| Vidéo H.264, 1080p | première image en 146–185 ms |

#### Archives

Lecture de RAR avec [rarchive](https://github.com/gelenmedya/rarchive), notre propre moteur, face à
l'UnRAR officiel (décodage et vérification de chaque CRC, archives dans le cache de fichiers) :

| Archive | UnRAR | rarchive |
|---|--:|--:|
| 1.3 GB, dictionnaire de 32 MB, 195 fichiers | 2.79 s | **0.28 s** (10×) |
| 400 MB, archive solide | 0.95 s | **0.21 s** (4.5×) |
| 400 MB, 520 fichiers | 1.03 s | **0.063 s** (16×) |

#### Copie

<img alt="Copie : rustyfiles face à l'Explorateur de fichiers, robocopy, FastCopy et TeraCopy" src="docs/readme/copy-speed.png" width="100%">

D'un SSD NVMe à un autre (C: vers E:), chaque outil jusqu'à ce qu'il indique avoir terminé, médiane de trois essais :

| | rustyfiles | Explorateur de fichiers / Files (moteur de Windows) | robocopy /MT:16 | FastCopy 5.12 | TeraCopy |
|---|--:|--:|--:|--:|--:|
| 10,000 petits fichiers (40 MB) | **1.0 s** | 17.0 s | **1.0 s** | 5.1 s | 5.3 s |
| 150 photos et clips (3.3 GB) | **0.70 s** | 1.32 s | 0.82 s | 0.98 s | 3.02 s |
| Un fichier de 4.3 GB | 1.53 s | 1.92 s | 1.66 s | **1.35 s** | 3.41 s |
| 10,000 petits fichiers vers un SSD sans DRAM (exFAT) | 3.9 s | 44.9 s | **2.0 s** | 32.5 s | 17.4 s |

Sur un disque à plateaux (y compris dans un boîtier USB), rustyfiles copie un fichier à la fois, comme l'Explorateur de fichiers.

#### Suppression et extraction

| | rustyfiles | Moteur de Windows (Explorateur de fichiers) |
|---|--:|--:|
| 20,000 fichiers (2.48 GB) vers la Corbeille | **0.02 s** | 2.3 s |
| Extraction d'un ZIP de 10,000 fichiers | **3.2 s** | 26.2 s |

La course à la Corbeille est [celle d'Arke](https://github.com/Koimsurai/Arke/blob/main/docs/benchmarks.md) : 20 dossiers de 1,000 fichiers,
chronométrés depuis la touche Suppr jusqu'à la disparition du dossier. Arke 0.12 a mis 22 ms sur les mêmes fichiers (médiane de trois ;
rustyfiles 19 ms).

Le moteur de copie gère lui-même les conflits de noms
(remplacer, ignorer ou garder les deux), se met en pause et reprend, peut vérifier chaque copie octet par octet et peut limiter sa
vitesse. Le script de test de copie est `crates/rf-win/examples/copybench.rs`.

Tous les chiffres : une seule machine (Ryzen 7 9800X3D, 32 GB, SSD NVMe, Windows 11), novembre et décembre 2026.

</details>

## Ce qu'il fait

- **Navigation.** Onglets que vous pouvez faire glisser hors de la fenêtre, sessions enregistrées, double volet, vues Détails, grille,
  liste, colonnes et Photos, regroupement, volet d'aperçu, étiquettes de couleur, l'Étagère, partages réseau, FTP et SFTP.
- **Fichiers.** Annuler et rétablir, renommage en masse, tailles de dossiers à la demande, utilisation du disque avec une treemap, le
  menu contextuel complet de l'Explorateur, glisser-déposer avec toutes les autres applications.
- **Archives.** ZIP, 7z, RAR, tar et ISO s'ouvrent comme des dossiers ; le contenu des ZIP, 7z et tar peut être modifié sur place.
- **Conversion.** Clic droit › Convertir transforme images, sons, vidéos, documents, tableaux et archives en
  d'autres formats.
- **Recherche.** Un index des noms de vos lecteurs, et la recherche rapide (<kbd>Alt</kbd>+<kbd>Space</kbd>) pour les
  applications, les fichiers, les signets et les paramètres de Windows.
- **Windows.** En option, le gestionnaire de fichiers par défaut, y compris <kbd>Win</kbd>+<kbd>E</kbd> et les boîtes Ouvrir et
  Enregistrer des autres applications. Expérimental : le Dock, Démarrer et le bureau, même à la place de l'Explorateur.
- **49 langues**, suivant celle du système.

<details>
<summary><b>Chaque fonctionnalité en détail</b></summary>

**Navigation.** Onglets que vous pouvez réordonner en les faisant glisser ou sortir dans une nouvelle fenêtre ; un onglet peut être épinglé
et nommé. Enregistrez les onglets d'une fenêtre, volets divisés compris, comme une session nommée et rouvrez-la plus tard. Un nouvel onglet
s'ouvre sur l'accueil ou sur le dossier où vous vous trouvez (Paramètres › Général). Double volet. Vues Détails, grille, liste et colonnes
(la liste peut se remplir colonne par colonne, comme dans l'Explorateur), une vue Photos qui dispose les images selon leur propre forme
(<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>6</kbd>), éléments compacts comme la vue compacte de l'Explorateur, regroupement,
volet d'aperçu, recherche, étiquettes de couleur, l'Étagère, bibliothèques, partages réseau, FTP et SFTP (les dossiers d'un serveur
s'ouvrent dans un onglet). Les Détails peuvent être triés par plusieurs colonnes : <kbd>Shift</kbd>+clic sur un deuxième en-tête.
Les miniatures sont conservées sur le disque : un dossier s'ouvre plus vite la deuxième fois (Paramètres › Fichiers).
Une colonne d'état Git. Tailles de dossiers à la demande : cliquez sur « Calculer la taille » ; elles sont conservées d'un redémarrage à
l'autre et peuvent indiquer la taille sur le disque. « Afficher l'utilisation du disque » sur un dossier ou un lecteur liste ce qui prend
la place, le plus gros en premier, à côté d'une treemap dans laquelle on navigue en cliquant, et trouve les fichiers de même contenu pour
envoyer les copies en trop à la Corbeille, en gardant un exemplaire de chaque. Les dossiers virtuels comme les Bibliothèques et la Galerie
s'ouvrent dans rustyfiles, et les appareils que Windows liste dans Ce PC (téléphones reliés en USB ou via Phone Link) apparaissent dans la
section Appareils de la page d'accueil. Les dossiers cloud que Windows connaît (OneDrive, Proton Drive, Dropbox, MEGA et
d'autres) se trouvent dans la barre latérale.

**Fichiers.** Annuler et rétablir pour les renommages, copies, déplacements, suppressions vers la Corbeille et l'aplatissement de
dossiers. Renommage en masse. Dupliquer, copier ou déplacer vers l'autre volet, et coller un texte copié ou une
image comme nouveau fichier. Comparer les dossiers des deux volets (<kbd>Shift</kbd>+<kbd>F2</kbd>) : ce qui manque à l'autre
dossier, ou y est dans une version plus ancienne, plus récente ou d'une autre taille, est marqué, « Sélectionner les différences »
sélectionne ce qu'il faut copier, et « Comparer aussi le contenu des volets » lit les fichiers qui semblent encore identiques. Des dates
qui diffèrent de deux secondes comptent comme identiques (FAT les enregistre à deux secondes près), mais un lecteur FAT ou exFAT peut
stocker l'heure locale : les fichiers qui y ont été copiés avant un changement d'heure peuvent alors apparaître plus récents ou plus
anciens d'une heure. Le menu contextuel complet de l'Explorateur avec Envoyer vers, glisser-déposer avec l'Explorateur, le
bureau, les navigateurs et Outlook, et des zones de dépôt sur les onglets, dossiers épinglés, dossiers et programmes. Envoyez
des fichiers à vos autres ordinateurs avec [Ferry](#ferry), et téléchargez avec [HyperDownload](#hyperdownload).

**Archives.** ZIP, 7z, RAR, la famille tar et ISO s'ouvrent comme des dossiers, y compris les ZIP, 7z et RAR protégés par mot de passe.
Ajout, suppression et renommage à l'intérieur des ZIP, 7z et tar. Création de ZIP, 7z et tar.zst sur tous les cœurs. La lecture est
assurée par [rarchive](https://github.com/gelenmedya/rarchive), notre propre moteur en Rust pur
(aussi [sur crates.io](https://crates.io/crates/rarchive)) : il décode une archive WinRAR de 1.3 GB
dix fois plus vite qu'UnRAR.

**Conversion.** Clic droit › Convertir écrit des images (JPEG, PNG, WebP, AVIF, GIF, ICO, JPEG XL, SVG et RAW d'appareil photo en
entrée), des sons (MP3, AAC, FLAC, WAV, AIFF, OGG, Opus en entrée), des vidéos (MP4, son seul, un GIF animé, une image
extraite), des documents (Markdown, HTML et texte vers PDF et DOCX, des images dans un seul PDF, des pages de PDF en images),
des tableaux (CSV, TSV, XLSX, ODS, JSON, HTML, Markdown) et des archives (vers ZIP, 7z ou tar.zst) dans d'autres formats, à côté des
originaux. Le code est le nôtre ; pour l'AAC et la vidéo, il utilise les encodeurs de Windows. Un clic du milieu sur un fichier ouvre un
anneau des formats qu'il peut devenir ; <kbd>Shift</kbd>+clic demande les options du format (qualité, débit, etc.) et peut les garder
par défaut. `rustyfiles convert <files> --to <format>` fait la même chose depuis un terminal.

**Windows.** En option, le gestionnaire de fichiers par défaut : les dossiers, <kbd>Win</kbd>+<kbd>E</kbd>, Ce PC
et la Corbeille s'ouvrent dans rustyfiles. En option aussi, les boîtes Ouvrir, Enregistrer et Sélectionner un dossier des autres
applications s'ouvrent dans rustyfiles (Paramètres › Avancé), et un bouton d'épingle y conserve un dossier de départ pour chaque
application. Les images et vidéos ouvertes dans Photos ou une autre application du Store arrivent avec leur dossier, pour que
Précédent et Suivant y fonctionnent. Les chemins `/select,` et `shell:` de l'Explorateur fonctionnent. Mica, le mode sombre et la
couleur d'accentuation du système. Quand un jeu ou un rendu sature le GPU, le dessin passe au CPU puis revient,
sans scintillement. Les Paramètres ont douze catégories, et la Configuration rapide de l'accueil liste ce qui permet de tirer le
meilleur parti de rustyfiles, chaque élément à un clic. Les lecteurs d'écran lisent la liste de fichiers, les onglets, la barre latérale,
la barre d'outils et la fenêtre Ouvrir et Enregistrer.

**Commandes dans la barre d'adresse.** Comme dans l'Explorateur : appuyez sur <kbd>Ctrl</kbd>+<kbd>L</kbd>, tapez `cmd`,
`powershell`, `wt` ou `code .` et appuyez sur <kbd>Enter</kbd>. Le texte est d'abord pris pour un emplacement (un
chemin, un lecteur, `%VAR%`, `shell:`) ; un dossier ou un fichier de ce nom dans le dossier ouvert l'emporte toujours.
Ce n'est que s'il n'existe aucun emplacement de ce type que le premier mot est cherché comme programme, comme le fait la boîte Exécuter,
et lancé dans le dossier ouvert. Rien n'est lancé à partir d'une complétion, et aucun droit d'administrateur n'est
demandé. Un interrupteur dans Paramètres › Fichiers et dossiers › Comportements permet de désactiver cette fonction.

**Organisation.** Des règles pour un dossier : conditions sur le nom, l'extension, le type, la taille et l'âge, et une action
(déplacer, déplacer dans un dossier construit à partir d'un modèle, renommer, ou la Corbeille). Une exécution manuelle affiche
chaque étape dans un aperçu et ne déplace rien avant Appliquer, et une exécution peut être annulée. Rien n'est supprimé
définitivement et rien n'est écrasé. Les règles qui s'exécutent d'elles-mêmes sont désactivées par défaut.

**Recherche.** La recherche rapide (<kbd>Alt</kbd>+<kbd>Space</kbd>) trouve les applications, les fichiers et dossiers, les signets
du navigateur et les pages de paramètres de Windows. Ce que vous ouvrez souvent passe en premier, et ce que vous avez choisi auparavant
pour les mêmes lettres est la première ligne.

**Langues.** 49 langues, suivant la langue d'affichage du système (ou choisissez-en une dans Paramètres ›
Général). L'interface est écrite en turc et en anglais ; les autres langues sont parties des formulations de la communauté
Files et sont traduites automatiquement à partir de là. Les noms et textes en écriture de droite à gauche se lisent de droite
à gauche (merci à @ialhabbal) ; l'interface elle-même n'est pas encore inversée. Les corrections sont les bienvenues :
chaque langue est un fichier JSON dans `crates/rf-app/locales/`.

</details>

<img alt="rustyfiles affichant un dossier de fonds d'écran Windows en vue grille, l'un d'eux sélectionné et montré dans le volet d'aperçu à droite, sur le fond HyperGlass" src="docs/readme/grid.png" width="100%">

## DirectLook

Sélectionnez un fichier et appuyez sur <kbd>Space</kbd> : vidéo et audio avec leur propre lecteur, images, texte et
code, le contenu des archives, et une fiche de détails pour tout le reste. Les touches fléchées permettent de parcourir le
dossier pendant qu'il reste ouvert ; sélectionnez deux fichiers et appuyez sur <kbd>Space</kbd> pour les comparer. Le texte peut être
sélectionné et copié. Il s'exécute comme un programme à part : une vidéo lourde ne pèse donc jamais sur le gestionnaire de
fichiers. Si vous l'activez, il fonctionne aussi dans l'Explorateur et sur le bureau (Paramètres › DirectLook).

## Ferry

Envoyez des fichiers et des dossiers à rustyfiles sur vos autres ordinateurs du même réseau, à la manière
d'AirDrop : clic droit › **Envoyer avec Ferry**. Désactivé tant que vous ne l'activez pas dans Paramètres › Ferry.

<img alt="Paramètres › Ferry avec deux appareils à proximité, un PC Windows jumelé avec sa vitesse mesurée et un MacBook avec une vitesse estimée ; une notification Windows demande s'il faut accepter des fichiers du MacBook, et la barre d'état affiche un transfert à 61 pour cent" src="docs/readme/ferry.png" width="100%">

<sub>Un dessin de Paramètres › Ferry avec des appareils inventés, dans les mots et la mise en page de l'application.</sub>

<details>
<summary><b>Comment fonctionne Ferry</b></summary>

- Chiffré de bout en bout (QUIC avec TLS 1.3), directement d'un appareil à l'autre : pas de serveur, pas de compte,
  rien ne quitte votre réseau.
- Jumelez vos appareils comme en Bluetooth : les deux affichent le même code à six chiffres. Les fichiers d'un appareil
  jumelé peuvent arriver sans demande ; pour tout le reste, on vous demande d'abord, dans une notification.
- Vous choisissez qui peut voir votre ordinateur : personne, vos appareils jumelés (par défaut), ou tout le monde pendant
  dix minutes. Tant que Paramètres › Ferry est ouvert, tout le monde peut le voir, afin qu'un nouvel appareil puisse le trouver.
- Un transfert interrompu reprend là où il s'était arrêté, et chaque fichier est vérifié avant de prendre
  son nom. Les fichiers reçus sont marqués comme téléchargés, si bien que SmartScreen demande confirmation avant qu'un programme
  parmi eux ne s'exécute.
- Chaque appareil affiche une vitesse estimée, et **Tester le débit** la mesure dans les deux sens en quelques secondes.
- L'application macOS parle le même protocole, décrit dans [docs/nearby-protocol.md](docs/nearby-protocol.md).
  Le pare-feu Windows peut vous interroger au sujet de Ferry : autorisez-le pour les réseaux privés.

</details>

## HyperDownload

Le gestionnaire de téléchargement de rustyfiles, un module complémentaire : Paramètres › Modules complémentaires › HyperDownload ›
**Installer**. Un fichier sur plusieurs connexions à la fois, mis en pause et repris là où il s'était arrêté, torrents et liens magnet,
une page Téléchargements, et des vidéos qui se lisent dans DirectLook avant d'être terminées. C'est un programme à
part ([code source](https://github.com/gelenmedya/hyperdownload), MIT), téléchargé seulement quand vous cliquez sur
Installer, vérifié d'abord par sa somme SHA-256, et supprimable à tout moment.

## Modules complémentaires

Paramètres › Modules complémentaires en propose deux autres, installés de la même façon et faits par nous (MIT) : **HyperTask**, un
gestionnaire de tâches dont la fenêtre ne se fige jamais ([code source](https://github.com/gelenmedya/hypertask)), que le Dock peut
ouvrir à la place du Gestionnaire des tâches de Windows, et **inalterm**, un terminal GPU pour Windows (expérimental,
[code source](https://github.com/gelenmedya/inalterm)). La page est une boutique : une liste
dont les lignes s'ouvrent pour les détails, chaque module marqué rustyfiles ou Communauté, avec une partie Thèmes qui
installe un thème de couleurs et l'applique.

## Expérimental sous Windows : HyperGlass, le Dock et le bureau

Désactivé par défaut et encore jeune : construit et essayé sur un seul PC à deux écrans. Attendez-vous à des aspérités, et merci de
signaler ce que vous trouvez. Dans trois des quatre façons de lancer rustyfiles (Paramètres › Général › Mode d'exécution de
rustyfiles), l'Explorateur continue de tourner en dessous et rien de Windows n'est retiré ni remplacé sur le disque. La
quatrième, rustyfiles comme shell de Windows, ne démarre pas l'Explorateur à l'ouverture de session ; un petit gardien rend
l'Explorateur si quelque chose tourne mal, et la désinstallation remet tout en place.

<img alt="Un bureau avec le Dock de rustyfiles en bas (trois îlots : Démarrer et recherche, les applications épinglées et ouvertes, la zone de notification et l'horloge), le panneau Démarrer du Dock ouvert à gauche avec des applications épinglées et des fichiers récents, HyperSearch au milieu avec les applications trouvées pour adobe, et le centre de contrôle à droite avec le Wi-Fi, le Bluetooth, l'Ethernet, le morceau en cours de lecture, le volume et la luminosité" src="docs/readme/shell.png" width="100%">

<sub>Démarrer, HyperSearch et le centre de contrôle, assemblés à partir de trois captures d'écran du même bureau (ils ne s'ouvrent pas tous en même temps).</sub>

<details>
<summary><b>Ce que fait chaque élément</b></summary>

- **HyperGlass** (Paramètres › Apparence) est un cinquième fond : le fond de la fenêtre est un verre qui
  déforme et dépolit ce qui se trouve derrière.
- **Le Dock** (Paramètres › Dock, un seul interrupteur) place trois îlots de verre en bas de chaque écran,
  à la place de la barre des tâches de Windows : un panneau Démarrer et une recherche qui lui sont propres, les applications ouvertes et
  épinglées avec des aperçus de fenêtres, les icônes de la zone de notification, un centre de contrôle et un panneau de notifications. Tant
  qu'il est activé, un appui sur la touche Windows ouvre le panneau Démarrer du Dock, et <kbd>Alt</kbd>+<kbd>Tab</kbd> ouvre son sélecteur.
  Désactivez le Dock et ceux de Windows reviennent.
- **Le bureau** dessiné par rustyfiles vient avec le Dock : votre fond d'écran et vos icônes, avec une option
  pour les coins arrondis.
- **Style du Dock** (Paramètres › Dock) : îlots séparés ou une seule barre, et les applications peuvent se placer juste à côté de
  Démarrer et de la recherche.
- **HyperIsland** (Paramètres › Dock › HyperIsland, désactivé par défaut) : l'îlot du milieu grandit vers le haut pour
  montrer ce qui vient de changer : le volume, la luminosité, le morceau qui a démarré, un casque, le chargeur,
  la langue du clavier, une clé USB qu'on peut retirer sans risque.
- **Comme shell.** Sans l'Explorateur, <kbd>Win</kbd>+<kbd>R</kbd>, <kbd>Win</kbd>+<kbd>I</kbd> et
  <kbd>Win</kbd>+<kbd>Space</kbd> fonctionnent, les Paramètres de Windows s'ouvrent, et une capture d'écran se fait avec
  <kbd>Win</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>, le bouton du centre de contrôle ou `rustyfiles --snip` ; sa
  notification peut copier le texte de l'image, lu par l'OCR de Windows.
- **HyperMouse** (désactivé par défaut) : le mouvement du pointeur devient flou, et le pointeur grossit
  quand vous secouez la souris.
- **La luminosité de chaque écran.** Windows n'a un curseur que pour l'écran intégré d'un ordinateur portable ; le centre de
  contrôle du Dock en a un pour chaque écran. Les écrans externes se règlent par DDC/CI, que presque tous les
  écrans de bureau des quinze dernières années parlent par DisplayPort, HDMI et DVI. Si un écran n'a
  pas de curseur, vérifiez que DDC/CI est activé dans son propre menu ; certaines stations d'accueil, certains commutateurs KVM et
  certains adaptateurs ne le transmettent pas.

</details>

## macOS (bêta)

Le même gestionnaire de fichiers, dessiné nativement avec AppKit et Liquid Glass, sur le même cœur en Rust : onglets,
double volet, toutes les vues, Quick Look avec <kbd>Space</kbd>, archives comme dossiers, renommage en masse, utilisation du disque,
l'Étagère, étiquettes de couleur, état Git, Se connecter à un serveur, Ferry et les mêmes 49 langues. Le Dock, le
bureau, HyperSearch et DirectLook restent pour l'instant sous Windows, et la version Mac de HyperDownload suivra dans
sa propre publication. Pour les Mac Apple silicon et Intel sous macOS 26 (Tahoe). Elle se met à jour toute seule, comme l'application Windows.

## Installation

> **Téléchargez rustyfiles uniquement depuis les Releases de ce dépôt, [rustyfiles.com](https://rustyfiles.com), Scoop, Homebrew ou [SourceForge](https://sourceforge.net/projects/rustyfiles/).** rustyfiles.org et les autres sites qui lui ressemblent ne sont pas à nous : rustyfiles.org distribue une copie contenant un mineur de cryptomonnaie caché ([#1204](https://github.com/gelenmedya/rustyfiles/issues/1204)).

**Windows.** [Télécharger rustyfiles-win-Setup.exe](https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-win-Setup.exe)
(environ 50 MB), puis ouvrez-le. Si Windows affiche « Windows a protégé votre PC », cliquez sur **Informations complémentaires**, puis sur
**Exécuter quand même** : le programme d'installation n'est pas encore signé numériquement, et chaque version est analysée sur
[VirusTotal](https://www.virustotal.com) (les liens vers les rapports sont à la fin de ses notes de version).
rustyfiles s'ouvre tout seul et figure dans votre menu Démarrer. Pas de mot de passe administrateur ; les mises à jour s'installent
discrètement en arrière-plan.

**macOS (bêta).** [Télécharger rustyfiles-mac.dmg](https://github.com/gelenmedya/rustyfiles/releases/latest/download/rustyfiles-mac.dmg),
ouvrez-le et glissez rustyfiles dans Applications. Il est signé et notarié par Apple, il s'ouvre donc comme n'importe quelle
autre app Mac.
Ou avec [Homebrew](https://brew.sh), depuis son propre [tap](https://github.com/gelenmedya/homebrew-rustyfiles) :

```
brew install --cask gelenmedya/rustyfiles/rustyfiles
```

<details>
<summary><b>Scoop, version portable, ARM64, gestionnaire de fichiers par défaut, désinstallation</b></summary>

**Avec [Scoop](https://scoop.sh) :**

```powershell
scoop bucket add rustyfiles https://github.com/gelenmedya/scoop-rustyfiles
scoop install rustyfiles/rustyfiles
```

**Portable ou ARM64 :** un zip portable et un programme d'installation ARM64 (`rustyfiles-win-arm64-Setup.exe`) se trouvent
sur la page des [Releases](https://github.com/gelenmedya/rustyfiles/releases). Windows 11 est requis
(Windows 10 n'a pas été testé). Un portage Linux est en cours sur main ; il n'y a pas encore de téléchargement pour Linux.

**Dossiers et <kbd>Win</kbd>+<kbd>E</kbd> dans rustyfiles :** activez Paramètres › Avancé › Définir comme
gestionnaire de fichiers par défaut. Vous pouvez le désactiver à tout moment.

**Désinstallation** comme pour toute application, depuis Paramètres Windows › Applications. Tout ce que rustyfiles a modifié revient à
l'Explorateur de fichiers.

**Les boîtes Ouvrir et Enregistrer des autres applications échouent ou plantent** après que les fichiers de rustyfiles ont été supprimés
sans désinstallation (un antivirus, une mise à jour cassée) ? Relancer rustyfiles règle le problème. S'il ne
démarre plus, cette commande PowerShell rend à chaque application la boîte de dialogue propre à Windows :

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\CLSID\{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}", "HKCU:\Software\Classes\CLSID\{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
```

**Plus aucun dossier ne s'ouvre** (« Windows ne parvient pas à accéder au périphérique, au chemin d'accès ou au fichier spécifié ») après
qu'un antivirus a supprimé les fichiers de rustyfiles ? L'entrée qui envoie les dossiers vers rustyfiles est toujours là et
pointe vers un programme qui n'existe plus. Ouvrez PowerShell (Win+R, `powershell`) et rendez les dossiers à l'Explorateur
de fichiers :

```powershell
Remove-Item -Recurse "HKCU:\Software\Classes\Folder\shell\open", "HKCU:\Software\Classes\Folder\shell\explore", "HKCU:\Software\Classes\rustyfiles.Archive" -ErrorAction SilentlyContinue
```

</details>

<details>
<summary><b>Compilation à partir du code source</b></summary>

Il vous faut [Rust](https://rustup.rs) 1.95 ou plus récent, et les Visual Studio Build Tools avec la charge de travail
« Développement Desktop en C++ » (une dépendance, zstd, compile du code C).

```powershell
git clone https://github.com/gelenmedya/rustyfiles
cd rustyfiles
.\scripts\install.ps1            # builds, then installs for your user
.\scripts\install.ps1 -Default   # also makes it the default file manager
.\scripts\install.ps1 -Uninstall
```

`cargo run --release -p rf-app --bin rustyfiles` le lance sans l'installer. L'application macOS se trouve dans `macos/` et
`crates/rf-mac`, en dehors de l'espace de travail Windows.

</details>

**Des questions ou des idées ?** Passez dire bonjour sur [Discord](https://discord.gg/rustyfiles), ou visitez
[rustyfiles.com](https://rustyfiles.com).

## Sous le capot

<details>
<summary><b>Clavier</b></summary>

| Touches | Action |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Nouvel onglet, fermer l'onglet, rouvrir l'onglet fermé |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> ou <kbd>Alt</kbd>+<kbd>D</kbd> | Barre d'adresse |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> | Recherche (<kbd>Enter</kbd> cherche aussi dans les sous-dossiers) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> | Palette de commandes |
| <kbd>Ctrl</kbd>+<kbd>P</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>A</kbd> | Trouver un dossier visité, trouver un onglet |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>1</kbd> … <kbd>6</kbd> | Détails, grille, colonnes, cartes, liste, Photos |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd>, <kbd>F6</kbd> | Double volet, changer de volet |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Copier, déplacer vers l'autre volet |
| <kbd>Shift</kbd>+<kbd>F2</kbd> | Comparer les deux volets |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>D</kbd> | Dupliquer |
| <kbd>Alt</kbd>+<kbd>P</kbd>, <kbd>Ctrl</kbd>+<kbd>B</kbd> | Volet d'aperçu, barre latérale |
| <kbd>Space</kbd> | DirectLook |
| <kbd>F2</kbd> | Renommer (renommage en masse avec plusieurs éléments sélectionnés) |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Annuler, rétablir |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Afficher les éléments masqués |

Chaque raccourci se modifie dans Paramètres › Actions : cliquez sur une commande, puis appuyez sur les nouvelles touches.

</details>

<details>
<summary><b>Organisation du projet</b></summary>

| Crate | Contenu |
|---|---|
| `crates/rf-app` | L'interface Windows, et ses deux programmes : `rustyfiles` et `directlook` (`src/look/`) |
| `crates/rf-win` | Intégration à Windows et au shell, le moteur des opérations sur les fichiers |
| `crates/rf-core` | Le modèle commun aux deux plateformes : emplacements, historique, entrées, formats |
| `crates/rf-archive` | Opérations sur les archives : parcourir, extraire, créer, modifier |
| `crates/rf-nearby` | Ferry, partagé avec l'application macOS |
| `crates/rf-convert` | Le cœur du convertisseur : ce qui devient quoi, et l'écriture |
| `crates/rf-launcher` | Le petit `rustyfiles.exe` que l'installateur place à côté de l'application |
| `crates/rf-linux` | Le portage Linux, en cours |
| `crates/rf-player` | Le lecteur vidéo et audio de DirectLook |
| `crates/rustdecoder` | Notre propre moteur vidéo, en cours de développement : MP4/MOV et MKV/WebM ; H.264, HEVC, VP9 et AV1 décodés sur la carte graphique via D3D11 Video, identiques au bit près à ffmpeg / dav1d dans ses tests ; ProRes et DNxHR sur le CPU ; audio et synchronisation A/V ([conception](docs/design/rustdecoder.md)) |
| `macos/`, `crates/rf-mac` | L'application macOS (AppKit) et son pont vers le cœur Rust |

L'interface Windows est construite avec [GPUI](https://gpui.rs), le framework derrière l'éditeur Zed. Sa
couche Windows est un fork qui ajoute le basculement GPU/CPU :
[gelenmedya/gpui-pre-windows](https://github.com/gelenmedya/gpui-pre-windows).

</details>

<details>
<summary><b>Variables d'environnement</b></summary>

| Variable | Effet |
|---|---|
| `RUSTYFILES_RENDERER` = `gpu`, `cpu` ou `auto` | Impose l'endroit où la fenêtre est dessinée |
| `RUSTYFILES_CONFIG_DIR` = dossier | Garde les paramètres dans un autre dossier (usage portable) |
| `RUSTYFILES_MULTI_INSTANCE=1` | Autorise plusieurs copies en même temps (tests) |
| `RUSTYFILES_FRAME_LOG=1` | Journalise les temps des images |
| `RUSTYFILES_LOOK_TRACE=1` | Écrit les temps de DirectLook sur stderr |
| `RUSTYFILES_MUTE=1` | DirectLook joue sans le son (tests) |

Les paramètres sont enregistrés dans `%APPDATA%\rustyfiles\settings.toml`, ceux de DirectLook dans `directlook.toml`
à côté.

</details>

<details>
<summary><b>Comment il est fabriqué</b></summary>

rustyfiles est écrit avec des outils de programmation par IA, et ce n'est pas un secret. Un seul développeur décide de ce qui est
construit et de la manière dont cela doit se comporter, essaie chaque changement sur un vrai PC (deux écrans, travail quotidien) et
écarte ce qui ne tient pas la route. L'IA écrit une grande part du code ; elle ne décide pas de ce qui est livré.

Ce qui garde cette démarche honnête :

- **Tests.** Plus de 4,000 tests automatisés tournent avant que chaque changement soit poussé.
- **Mesures.** Les chiffres de vitesse viennent d'un test intégré à l'application (Paramètres › Test de vitesse),
  si bien que chacun peut les vérifier sur sa propre machine.
- **Signalements.** Les bogues viennent des personnes qui l'utilisent. Chaque issue reçoit une réponse, la correction se fait
  au grand jour, et la personne qui a signalé le problème est invitée à l'essayer avant la fermeture.
- **Le code.** Tout est ici, sous licence MIT, pour être lu et jugé.

Pourquoi Rust : un gestionnaire de fichiers doit rester rapide avec 100,000 fichiers dans un dossier, et ne jamais perdre les données
de quiconque. Rust offre la vitesse sans ramasse-miettes, et écarte des familles entières de plantages avant la
livraison. rustyfiles est une application neuve, écrite de zéro, et non une réécriture de l'Explorateur ; elle tourne à côté de
l'Explorateur et ne modifie rien de Windows sur le disque.

</details>

## Statut

rustyfiles est jeune, et son auteur l'utilise chaque jour à la place de l'Explorateur. L'application macOS est une première
bêta sur le même cœur, et un portage Linux grandit sur main. Les signalements de bogues et les pull requests sont les bienvenus.

## Dans la presse

- [Windows File Explorer feels boring after switching to this free, open-source file manager](https://www.howtogeek.com/windows-file-explorer-boring-switching-to-free-open-source-file-manager/), How-To Geek, décembre 2026
- [RustyFiles for Windows 11: File Explorer Alternative Adds Dual Panes, Fast Previews and Malware Warnings](https://windowsforum.com/news/rustyfiles-for-windows-11-file-explorer-alternative-adds-dual-panes-fast-previews-and-malware-warnings.456774/), WindowsForum, décembre 2026

## Référencé sur

- [AlternativeTo](https://alternativeto.net/software/rustyfiles/about/), comme alternative à l'Explorateur de fichiers
- [Awesome GPUI](https://github.com/zed-industries/awesome-gpui#productivity), dans la section Productivity
- [Awesome Rust](https://github.com/rust-unofficial/awesome-rust#file-manager), dans la section File manager
- [Scoop](https://scoop.sh), depuis son propre bucket (voir [Installation](#installation))
- [Homebrew](https://brew.sh), depuis son propre tap (voir [Installation](#installation))

## Contributeurs

Plus de cent personnes ont envoyé du code à rustyfiles. Celles qui en ont fait le plus jusqu'ici : [oakawol](https://github.com/oakawol), [denfry](https://github.com/denfry), [ElectroUndead](https://github.com/ElectroUndead), [pham-noah](https://github.com/pham-noah), [MSedgeMC](https://github.com/MSedgeMC), [NKrN2](https://github.com/NKrN2), [jokwa135](https://github.com/jokwa135), [ericplane](https://github.com/ericplane), [EgeKayseri](https://github.com/EgeKayseri), [RightFS](https://github.com/RightFS), [Ruchir317](https://github.com/Ruchir317), [JosueMeserom](https://github.com/JosueMeserom).

Ces personnes ont trouvé et signalé en privé des problèmes de sécurité, pour qu'ils soient corrigés avant que quiconque d'autre le sache : [Ruchir317](https://github.com/Ruchir317), [ericplane](https://github.com/ericplane), [nqt-mnm](https://github.com/nqt-mnm), [Liam-G](https://github.com/Liam-G), [AlvistCruise](https://github.com/AlvistCruise), [pmrochen](https://github.com/pmrochen).

Toutes les personnes qui ont ouvert une issue, testé une bêta ou répondu à quelqu'un sur Discord en font aussi partie. La liste complète est sur [GitHub](https://github.com/gelenmedya/rustyfiles/graphs/contributors).

## Soutiens

rustyfiles est gratuit et le restera. Ces personnes soutiennent son développement sur [GitHub Sponsors](https://github.com/sponsors/gelenmedya) et [Buy Me a Coffee](https://buymeacoffee.com/ozerguzel). Merci !

- [mul0095](https://github.com/mul0095)
- [nqt-mnm](https://github.com/nqt-mnm)

## Remerciements

rustyfiles repose sur le travail d'autres personnes et a emprunté beaucoup d'idées en chemin.

[Files](https://github.com/files-community/Files) a montré ce que peut être un gestionnaire de fichiers moderne pour
Windows. Ses fonctionnalités nous ont servi de liste de référence, ses paramètres et sa mise en page ont façonné les nôtres, et son
approche pour remplacer l'Explorateur comme gestionnaire de fichiers par défaut a guidé la nôtre. Merci à la communauté Files.

[GPUI](https://gpui.rs), le framework d'interface de l'éditeur [Zed](https://github.com/zed-industries/zed),
dessine chaque pixel de rustyfiles sous Windows sur le GPU, et rend possible une fenêtre aussi rapide. Merci
à l'équipe de Zed de l'avoir construit et partagé, et à [Longbridge](https://github.com/longbridge/gpui-kit)
pour gpui-kit, les composants sur lesquels nous nous appuyons.

DirectLook reprend l'idée de Quick Look sur macOS, et de [QuickLook](https://github.com/QL-Win/QuickLook)
de Paddy Xu, qui l'a apportée en premier sous Windows. rarchive a appris le format RAR à partir du code source d'UnRAR
d'Alexander Roshal.

Construit avec [windows-rs](https://github.com/microsoft/windows-rs), [Velopack](https://velopack.io)
(installation et mises à jour), les icônes [Lucide](https://lucide.dev), [zip](https://github.com/zip-rs/zip2),
[sevenz-rust2](https://github.com/hasenbanck/sevenz-rust), [tar](https://github.com/alexcrichton/tar-rs),
[notify](https://github.com/notify-rs/notify) et bien d'autres crates. Les images utilisent
[Bricolage Grotesque](https://github.com/ateliertriay/bricolage) d'Atelier Triay,
[Instrument Sans](https://fonts.google.com/specimen/Instrument+Sans) et
[Doto](https://fonts.google.com/specimen/Doto). La police d'interface intégrée Inal Sans est
[Cal Sans UI](https://github.com/calcom/sans-ui) de Mark Davis, renommée et dotée d'un hinting (SIL OFL 1.1, dans
`crates/rf-app/assets/fonts`).

## Politique de signature du code

Signature de code gratuite fournie par [SignPath.io](https://about.signpath.io), certificat de [SignPath Foundation](https://signpath.org).

Seuls les fichiers compilés à partir de ce dépôt par son workflow de publication GitHub Actions sont signés, et chaque version est
approuvée à la main avant d'être signée. Les programmes qui viennent d'autres projets et sont livrés avec rustyfiles ne sont pas signés
par nous.

- Committers et relecteurs : [gelenmedya](https://github.com/gelenmedya). Les pull requests des autres contributeurs sont relues par eux
  avant d'être fusionnées.
- Approbateurs : [gelenmedya](https://github.com/gelenmedya).

Confidentialité : rustyfiles n'a aucune télémétrie. Ce programme ne transférera aucune information vers d'autres systèmes en réseau, sauf
demande expresse de l'utilisateur ou de la personne qui l'installe ou l'exploite. Les connexions qu'il peut établir, et la façon de
désactiver chacune d'elles, sont listées dans la [politique de confidentialité](PRIVACY.md).

## Licence

MIT, voir [LICENSE](LICENSE). Le fork de GPUI conserve la licence Apache-2.0 de Zed dans son propre dépôt.
