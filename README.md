<div align="center">

<img src="build/icon.png" alt="" width="96">

# PrimaPorts

**Ce qui est branché sur votre PC, sur quelle prise, et ce que ça consomme. En temps réel.**

**Français** · [English](README.en.md)

[![Dernière version](https://img.shields.io/github/v/release/SkyFrostYT/PrimaPorts?label=version&color=16a35a)](https://github.com/SkyFrostYT/PrimaPorts/releases/latest)
![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4)
[![Téléchargements](https://img.shields.io/github/downloads/SkyFrostYT/PrimaPorts/total?label=t%C3%A9l%C3%A9chargements&color=444852)](https://github.com/SkyFrostYT/PrimaPorts/releases)

### [⬇ Télécharger PrimaPorts pour Windows](https://github.com/SkyFrostYT/PrimaPorts/releases/latest)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-dark.png">
  <img src="docs/screenshot-light.png" alt="Fenêtre de PrimaPorts : prises utilisées, appareils connectés, alimentation et activité">
</picture>

## Pourquoi PrimaPorts ?

Windows sait parfaitement ce qui est branché sur votre ordinateur, mais l'information est éparpillée
dans le Gestionnaire de périphériques, les paramètres Bluetooth et ceux de l'alimentation.
PrimaPorts rassemble tout dans une seule fenêtre claire : un coup d'œil suffit pour savoir **quelle
prise est utilisée, par quoi, à quelle vitesse et avec quelle puissance**.

## Fonctionnalités

- **Prises du PC** : chaque prise occupée (USB‑A, USB‑C, HDMI, DisplayPort, jack, Ethernet, Bluetooth, alimentation) avec l'appareil qui y est branché.
- **Réseau en direct** : toutes les connexions (Ethernet, Wi‑Fi, 4G/5G, partage de connexion d'un téléphone en USB ou Bluetooth) avec leur débit reçu et envoyé, mis à jour chaque seconde, et un graphique de la dernière minute dans leur fiche. Pour le Wi‑Fi : nom du réseau, signal, norme (Wi‑Fi 5, 6, 6E, 7), bande et canal.
- **Stations d'accueil** : un dock USB‑C (Lenovo, Dell, HP, générique…), USB (DisplayLink) ou Thunderbolt apparaît comme un seul appareil, avec ses écrans, son Ethernet et ce qui est branché dessus rangés en dessous. Une seule notification quand on le branche ou le débranche.
- **Appareils connectés** : souris, claviers, clés USB et disques, écrans, casques, téléphones… avec la prise exacte, la vitesse négociée (12 Mbit/s, 480 Mbit/s, 5 Gbit/s…) et la puissance que chaque appareil USB demande.
- **Conseils** : PrimaPorts signale un appareil qui tourne moins vite qu'il ne le pourrait (SSD sur une prise USB 2, hub ou câble trop lent) en proposant une prise libre plus rapide, et une prise qui doit fournir plus de courant qu'elle n'en garantit (hub non alimenté chargé de disques).
- **Schéma du PC** : placez une fois chaque prise sur le côté du PC où elle se trouve (glisser-déposer ou clavier) ; les prises libres et occupées se repèrent d'un coup d'œil, et les conseils disent « à droite », « à l'arrière »…
- **Vos appareils** : renommez-les (« Disque photos »), coupez les notifications d'un appareil bavard, éjectez un disque USB en toute sécurité depuis sa fiche (PrimaPorts dit quel programme bloque, le cas échéant).
- **Bluetooth** : seuls les appareils réellement connectés apparaissent, avec leur niveau de batterie quand ils le communiquent.
- **Alimentation** : puissance tirée du chargeur, recharge de la batterie, consommation du PC mesurée sur batterie, capacité et tension de la batterie.
- **Temps réel** : un appareil apparaît dès qu'on le branche et disparaît dès qu'on le retire. Le journal d'activité garde la trace de chaque branchement.
- **Discret** : fermer la fenêtre la range près de l'horloge. PrimaPorts continue de veiller et envoie une notification Windows à chaque branchement.
- **À votre style** : six styles prêts à l'emploi (Prima, Bureau, Néon, Rétro, Bonbon, Nuit) ou un réglage fin : mode clair, sombre ou automatique, 8 couleurs d'accent ou une couleur libre, 4 ambiances, 4 packs d'icônes (Contour, Duo, Couleurs, Emoji), 4 logos (aussi pour l'icône près de l'horloge), coins, densité et police.
- **Bilingue** : interface en français et en anglais, selon la langue de Windows ou au choix.
- **Ultra léger** : écrit en Rust. Une analyse prend quelques dizaines de millisecondes, rien ne tourne entre deux branchements (c'est Windows qui prévient PrimaPorts) et, fenêtre fermée, il ne reste qu'un petit programme de quelques mégaoctets près de l'horloge.
- **Pratique** : raccourci global pour ouvrir PrimaPorts de n'importe où (désactivé par défaut), lancement au démarrage de Windows, export en CSV, JSON ou texte, recherche rapide (`Ctrl K`), thème clair ou sombre, interface qui s'adapte à la taille de l'écran.

<div align="center">
  <img src="docs/screenshot-details.png" alt="Détail d'un appareil : prise utilisée, vitesse négociée et puissance demandée" width="88%">
  <br><sub>Le détail d'un appareil : prise, vitesse, puissance, identifiants.</sub>
</div>

<div align="center">
  <img src="docs/screenshot-customize.png" alt="Panneau Personnaliser : styles prêts à l'emploi, mode, couleur d'accent, ambiance" width="60%">
  <br><sub>Le panneau « Personnaliser » : styles prêts à l'emploi, couleurs, packs d'icônes et de logo.</sub>
</div>

## Installation

1. Téléchargez la [dernière version](https://github.com/SkyFrostYT/PrimaPorts/releases/latest) :
   - **`PrimaPorts-Setup-x.y.z.exe`** : installeur, avec raccourcis sur le Bureau et dans le menu Démarrer (recommandé) ;
   - **`PrimaPorts-x.y.z-portable.exe`** : version sans installation, à lancer directement.
2. Lancez le fichier. L'exécutable n'étant pas signé numériquement, Windows SmartScreen peut afficher
   « Windows a protégé votre ordinateur » : cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.

**Configuration requise :** Windows 10 ou 11, 64 bits. Aucun droit administrateur n'est nécessaire.
PrimaPorts affiche son interface avec WebView2, déjà présent sur Windows 10 et 11 à jour (l'installeur l'ajoute si besoin).

**Vous aviez la version 1.x ?** Désinstallez-la d'abord (*Paramètres* → *Applications*). Le journal, les réglages, les surnoms et la puissance du chargeur sont repris ; l'apparence choisie et le schéma du PC sont à refaire une fois.

## Utilisation

| Action | Comment |
| --- | --- |
| Voir le détail d'un appareil | Cliquer sur sa ligne, ou sur sa prise dans « Prises du PC » |
| Indiquer la puissance du chargeur | Panneau Alimentation → *Indiquer sa puissance* |
| Mesurer la consommation du PC | Débrancher le chargeur une dizaine de secondes |
| Passer du français à l'anglais | Bouton **FR / EN** en haut à droite |
| Changer de style, de couleurs, d'icônes ou de logo | Bouton palette en haut à droite, ou menu **…** → *Personnaliser l'apparence* |
| Renommer, couper les notifications, éjecter | Fiche de l'appareil (cliquer sur sa ligne) |
| Placer les prises sur le schéma du PC | « Prises du PC » → bouton schéma → *Placer* |
| Notifications, conseils, raccourci, démarrage | Menu **…** → *Paramètres* (ou `Ctrl ,`) |
| Exporter | Menu **…** en haut à droite |
| Réanalyser · Rechercher · Zoom | `F5` · `Ctrl K` · `Ctrl +` / `Ctrl -` / `Ctrl 0` |
| Quitter vraiment | Clic droit sur l'icône près de l'horloge → *Quitter* |

## Vie privée

PrimaPorts fonctionne **entièrement hors ligne** : aucune connexion Internet, aucune télémétrie, aucun compte.
Le journal et les réglages restent sur votre PC, dans `%APPDATA%\PrimaPorts`.

Avant de partager un export sur un forum, cochez **Exports anonymes** dans le menu **…** : le nom du PC, les numéros de série, les adresses MAC et Bluetooth, les noms des appareils Bluetooth (souvent « iPhone de Prénom »), ceux des volumes et les noms que vous avez donnés à vos appareils sont retirés.

## Comment ça marche

- **Tout en Rust, sans PowerShell ni WMI.** La liste des périphériques est lue auprès de Windows (SetupAPI) en un seul passage ; les prises USB, leur type, la vitesse négociée et la puissance déclarée sont lues auprès des contrôleurs USB, comme le fait l'outil USBView de Microsoft ; les écrans par l'API d'affichage de Windows et leur EDID ; la batterie, le réseau et les disques par leurs pilotes.
- **Rien ne tourne pour rien.** Windows prévient PrimaPorts à chaque branchement, passage secteur / batterie, câble réseau ou prise jack ; l'analyse n'est relancée qu'à ce moment-là (plus un contrôle de sécurité toutes les 30 s fenêtre ouverte, toutes les 5 min sinon).
- **Fenêtre fermée, mémoire rendue.** La fenêtre (moteur web WebView2) est détruite 30 s après avoir été cachée et recréée à la réouverture : il ne reste qu'un petit programme près de l'horloge.
- L'application est construite avec [Tauri 2](https://tauri.app) ; l'interface (HTML, CSS, JavaScript) est intégrée au programme.

## Bon à savoir

- La puissance affichée pour un appareil USB est **le maximum qu'il déclare**, pas une mesure en direct.
- Windows ne communique pas la puissance du chargeur : vous l'indiquez une fois dans le panneau Alimentation.
- Sur secteur, Windows ne mesure que la recharge de la batterie. La consommation du PC est donc **estimée** à partir des mesures faites sur batterie.
- Seules les prises USB sont connues à l'avance. Une prise HDMI, jack ou Ethernet n'apparaît que lorsqu'elle sert.
- Avec un adaptateur USB‑C vers HDMI, Windows indique souvent « DisplayPort ».
- Un écran branché en USB‑C est rattaché à sa prise quand Windows en donne un indice sûr (hub USB de l'écran, appareil de son fabricant ou à son nom, appareil « Billboard » seul sur la prise). Windows ne dit jamais par quelle prise passe l'image : sans indice, l'écran d'un PC portable est affiché « en USB‑C » (sur la seule prise USB‑C libre quand il n'y en a qu'une), et vous pouvez indiquer la prise une fois dans sa fiche (**Branché sur**). PrimaPorts retient alors la sortie vidéo du PC (carte graphique et connecteur), qui mène toujours à la même prise, et reconnaît tout écran branché ensuite au même endroit ; il l'apprend aussi seul dès qu'un écran donne un indice sûr.
- Windows ne communique pas la puissance échangée en USB Power Delivery. Pour un écran portable alimenté par le PC, **Mesurer sa consommation** (dans sa fiche) la mesure sur batterie (consommation du PC avec l'écran, puis sans) : une valeur indicative, retenue pour ce modèle d'écran.
- Une station d'accueil est reconnue à ce qu'elle contient en plus d'un simple hub (appareil « Billboard » pour la vidéo, carte réseau, adaptateur DisplayLink). Une station Thunderbolt 3 a son propre contrôleur USB : PrimaPorts ne compte plus ses prises comme celles du PC, mais ne peut pas toujours dire sur quelle prise Thunderbolt du PC elle est branchée. Windows ne dit pas si c'est la station qui recharge le PC.
- Les conseils de vitesse reposent sur ce que Windows sait de l'appareil (il le lit dans ses descripteurs USB). Les conseils de puissance comparent le maximum déclaré à ce qu'une prise garantit (2,5 W en USB 2, 4,5 W en USB 3, 7,5 W en USB‑C) : beaucoup de prises fournissent davantage, d'où la formulation prudente.
- Le débit en direct n'est mesuré que fenêtre ouverte (une lecture des compteurs de Windows par seconde) : fenêtre fermée, rien ne tourne. Le Wi‑Fi et la 4G/5G ne déclenchent ni notification ni ligne dans le journal, puisqu'ils se connectent seuls (sortie de veille, changement de réseau). Le nom du réseau Wi‑Fi est retiré des exports anonymes.
- En cas de doute, l'export JSON (menu **…**) contient une section `diagnostic` avec les données brutes des prises et des écrans.

## Compiler depuis les sources

Prérequis : [Rust](https://rustup.rs) (stable, avec les outils de compilation Visual Studio) et [Node.js](https://nodejs.org) 20 ou plus récent.

```bash
npm install
npm run dev
```

Pour produire l'installeur (`target/release/bundle/nsis/`) et le programme seul (`target/release/PrimaPorts.exe`, utilisable comme version portable) :

```bash
npm run build
```

Tests :

```bash
npm test
cargo test --workspace
```

`npm test` vérifie l'interface (textes, exports anonymes, apparence) ; `cargo test` le cœur (prises, conseils, réglages, journal) et, sous Windows, la collecte réelle, l'éjection et la surveillance.

Outils :
- `cargo run --release -p primaports-core --bin primaports-collect` affiche l'instantané du PC en JSON (`--bench 30` : vitesse de la collecte) ;
- `tools\compare.ps1` compare, sur votre PC, le collecteur Rust à l'ancien collecteur PowerShell ;
- `tools\measure.ps1 -Exe <programme>` mesure la mémoire et le processeur utilisés, fenêtre cachée puis ouverte.

À chaque envoi sur GitHub, l'intégration continue (`.github/workflows/ci.yml`) lance les tests et le collecteur sur Windows, puis construit l'installeur et la version portable (téléchargeables dans l'onglet *Actions*). Le workflow `bench.yml` mesure côte à côte la consommation de la version 1.3.0 (Electron) et de la version Rust.

**Publier une version** : mettre à jour `version` dans `package.json` (et `Cargo.toml`), puis sur GitHub *Releases* → *Draft a new release*, créer un tag qui contient ce numéro (ex. `v2.0.0`) et publier. Le workflow `.github/workflows/release.yml` construit l'application depuis ce tag et ajoute à la release l'installeur, la version portable et leurs empreintes SHA‑256. Pour une release déjà publiée : *Actions* → *Release* → *Run workflow*.

| Dossier / fichier | Rôle |
| --- | --- |
| `crates/core/` | Cœur en Rust : collecte native (`collect/`), surveillance (`watch.rs`), prises et conseils (`ports.rs`), réglages et journal (`engine.rs`), textes des notifications (`text.rs`). |
| `src-tauri/` | Application Tauri : icône près de l'horloge, fenêtre, notifications, raccourci global, démarrage avec Windows, commandes appelées par l'interface. |
| `ui/` | Interface (HTML, CSS, JavaScript) ; `ui/bridge.js` la relie au programme Rust, `ui/i18n.js` contient les textes français et anglais. |
| `ui/privacy.js` | Exports anonymes. |
| `ui/style.js` | Personnalisation : styles prêts à l'emploi, couleurs, ambiances, packs d'icônes et de logos. |
| `test/` | Tests de l'interface (`npm test`). |
| `tools/` | Comparaison avec l'ancien collecteur PowerShell (`legacy-collector/`), mesures de consommation. |
| `build/` | Script qui génère les icônes (`python build/make-icons.py`). |
