<p align="center">
  <img src="assets/logo.svg" alt="Steam Image Finder" width="120" height="120">
</p>

<h1 align="center">Steam Image Finder</h1>

<p align="center">
  Retrouvez en un instant les images d'un jeu Steam (icône, header, capsule, hero, logo…)<br>
  depuis le cache local de Steam, <strong>sans aucune requête réseau</strong>.
</p>

---

## Fonctionnalités

- **Recherche instantanée** par nom de jeu ou par ID Steam (AppID), avec classement par pertinence.
- **100 % hors ligne** : aucune requête HTTP. Les noms et les types sont lus directement dans le fichier local `appcache/appinfo.vdf` de Steam.
- **Filtres d'images** (cumulables) : Icône, Header, Capsule, Hero, Hero flou, Logo. Seuls les éléments possédant ces images sont listés, avec un aperçu par type sélectionné.
- **Filtre par type** : Game, DLC, Music, Application, etc.
- **Bouton Copier** à droite de chaque élément : place les fichiers dans le presse-papiers de Windows (le bouton passe au vert « Copié » avec une coche animée). Il suffit ensuite de faire `Ctrl+V` dans n'importe quel dossier.
  - sans filtre d'image : le dossier complet de l'élément est copié ;
  - avec filtre(s) : uniquement les images correspondantes.
- **Page de détail** : un clic sur le titre d'un jeu affiche tous ses fichiers (aperçu, type, nom, taille, chemin), chacun avec ses propres boutons *Copier* et *Afficher*.
- **Ouvrir** le dossier (ou sélectionner directement le fichier dans l'Explorateur) et **copier l'ID**.
- Miniatures chargées en arrière-plan, liste virtualisée : fluide même avec des milliers d'éléments.

## Prérequis

- Windows 10 / 11 avec Steam installé (la bibliothèque doit avoir été ouverte au moins une fois pour remplir `appcache\librarycache`).
- Pour compiler : [Rust](https://rustup.rs/) (édition 2024, Rust 1.85 ou plus récent).

## Lancer

```powershell
cargo run --release
```

ou, après compilation, lancez directement `target\release\steam-image-finder.exe`.

### Dossier Steam

Par défaut, l'application cherche `C:\Program Files (x86)\Steam` puis `C:\Program Files\Steam`. Pour utiliser un autre emplacement :

| Méthode | Exemple |
| --- | --- |
| Bouton **Changer…** en bas de la fenêtre | sélection via l'explorateur |
| Argument en ligne de commande | `steam-image-finder.exe "D:\Games\Steam"` |
| Variable d'environnement | `$env:STEAM_PATH = "D:\Games\Steam"` |

## Compiler

```powershell
git clone <url-du-depot>
cd Steam-Finder
cargo build --release
```

L'exécutable est produit dans `target\release\steam-image-finder.exe`. Le profil *release* active LTO et supprime les symboles pour obtenir un binaire compact. En mode release, aucune console n'est ouverte.

## Utilisation

1. **Rechercher** : tapez un nom (`portal`, `cyberpunk`…) ou un ID (`620`). Plusieurs mots sont acceptés, l'ordre n'a pas d'importance.
2. **Filtrer** : cliquez sur une ou plusieurs puces d'images (*Icône*, *Header*…) et/ou choisissez un type dans la liste déroulante. *Toutes* réinitialise le filtre d'images.
3. **Copier** : cliquez sur **Copier** à droite d'un élément, puis collez (`Ctrl+V`) dans le dossier de votre choix.
4. **Détails** : cliquez sur le titre d'un jeu pour voir tous ses fichiers. `Échap` ou **Retour** pour revenir à la liste.
5. **Ouvrir / ID** : *Ouvrir* affiche le dossier dans l'Explorateur, *ID* copie l'AppID.
6. **Rescanner** : après un changement dans la bibliothèque Steam, cliquez sur *Rescanner*.

## Fonctionnement

Steam stocke ses images dans `Steam\appcache\librarycache`, avec un sous-dossier par AppID. Les fichiers sont soit à la racine du dossier, soit dans un sous-dossier nommé par un hash :

| Type | Fichier |
| --- | --- |
| Icône | `<hash sha1 de 40 caractères>.jpg` |
| Header | `header.jpg`, `library_header.jpg` |
| Capsule | `library_600x900.jpg`, `library_capsule.jpg` |
| Hero | `library_hero.jpg` |
| Hero flou | `library_hero_blur.jpg` |
| Logo | `logo.png` |

Le nom du jeu n'apparaît pas dans ces dossiers : il est lu depuis `appcache\appinfo.vdf` (format binaire v41), analysé localement par [`src/appinfo.rs`](src/appinfo.rs). Si ce format change, la liste reste utilisable par ID et un avertissement est affiché.

## Structure du projet

```
assets/                logo (SVG) et icône de l'application (PNG)
src/main.rs            point d'entrée et fenêtre
src/app.rs             état de l'application, actions, presse-papiers
src/platform.rs        intégration Windows (Explorateur, presse-papiers de fichiers)
build.rs                intégration de l'icône dans l'exécutable (assets/icon.ico)
src/steam/
  appinfo.rs           lecture de appinfo.vdf (noms et types)
  assets.rs            détection des images (icône, header, capsule…)
  library.rs           scan du cache, recherche et filtres
src/ui/
  theme.rs             couleurs, police et style
  widgets.rs           boutons, aperçus et utilitaires de mise en page
  list.rs              vue liste (recherche, filtres, cartes)
  detail.rs            page de détail d'un jeu
  footer.rs            barre d'état et dossier Steam
  thumbnails.rs        chargement asynchrone des miniatures
```
## Limites

- Windows uniquement (presse-papiers de fichiers et Explorateur).
- Seules les images déjà présentes dans le cache local de Steam sont disponibles : un jeu jamais affiché dans la bibliothèque peut ne pas avoir toutes ses images.

## Licence

Distribué sous licence [MIT](LICENSE). Steam et le logo Steam appartiennent à Valve Corporation ; ce projet n'est pas affilié à Valve.
