# Bouchon ! sur Android

L'APK Android est construit par GitHub Actions. On n'a rien à installer sur le Mac pour l'obtenir :
on pousse sur `main` (ou on pose un tag `v*`) et on télécharge l'APK sur le téléphone.

![Icône](../android/res/mipmap-xxxhdpi/ic_launcher.png)

## Comment l'APK est construit

- **Workflow** : [`.github/workflows/android.yml`](../.github/workflows/android.yml), sur un runner `ubuntu-24.04`.
- **Outil** : [cargo-quad-apk](https://github.com/not-fl3/cargo-quad-apk), la colle Android de miniquad/macroquad
  (`cargo quad-apk build --release`). Il est installé depuis GitHub à un commit épinglé : la version de crates.io
  (2022) et l'image Docker `notfl3/cargo-apk` (2024, Rust 1.79) sont trop anciennes pour nos dépendances
  (nanoserde 0.2 demande Rust 1.81).
- **Versions épinglées** (en tête du workflow) : Rust `1.99.1`, NDK r28c (`28.2.13676358`), SDK Android 36.
  Pour les monter : changer la valeur, pousser, vérifier que le run reste vert.
- **Un seul APK** contenant les deux architectures : `arm64-v8a` (tous les téléphones récents) et
  `armeabi-v7a` (vieux téléphones 32 bits). Android 8.0 minimum.
- **Version** : `versionCode` = numéro du run GitHub (il ne fait que croître, donc chaque APK s'installe
  par-dessus le précédent) ; `versionName` = le tag (`0.2.0` pour `v0.2.0`), ou sinon la version de
  `Cargo.toml` suivie de `-dev.<run>+<commit>`. La CI injecte ces deux valeurs dans sa copie de `Cargo.toml` ;
  rien à faire à la main.
- **Réglages Android** : section `[package.metadata.android]` de `Cargo.toml` (nom du paquet
  `fr.guiwald.bouchon`, nom affiché, portrait, plein écran, icône…). Pas de dossier `assets` : le jeu embarque
  ses ressources avec `include_bytes!`.
- **Permission** : `android.permission.VIBRATE` (permission ordinaire, accordée à l'installation) pour les
  vibrations, appelées par JNI dans `src/haptics.rs` (`VibrationEffect` et `VibrationAttributes`
  à partir d'Android 13, `Vibrator.vibrate(long)` avant).
- **Icône** : `android/res/` est généré par `python3 android/make_icon.py` (Pillow). Icône adaptative
  (Android 8+), variante ronde et calque monochrome (icônes à thème d'Android 13+). Pour la changer : modifier
  le script, le relancer, commiter `android/`.
- **Musique sous licence** : le thème des menus, « Let's Start », n'est pas dans ce dépôt public. Le workflow
  le prend dans le dépôt privé `Guiwald/assets-jeux` avec une clé de déploiement en lecture seule (secret
  `ASSETS_JEUX_KEY`), puis `build.rs` l'embarque dans `libbouchon.so`. Sans lui, le build échoue
  (`BOUCHON_MUSIQUE_EXIGEE=1`) : aucun APK ne sort sans la musique. Le run vérifie que le morceau est dans la
  bibliothèque de chaque ABI et qu'aucun fichier audio brut n'est dans l'APK. Détails :
  `assets/sous_licence/LISEZMOI.md`.
- **Signature** : voir plus bas. Sans clé configurée, l'APK est signé avec une clé de debug jetable et le
  run le signale par un avertissement (annotation et encadré dans le résumé).

Chaque run affiche un résumé (onglet *Summary*) : nom du fichier, taille, versions, architectures, type de
signature et empreinte du certificat.

## Quand l'APK est-il produit ?

| Événement | Résultat |
|---|---|
| push sur `main` | APK en **artefact** du run, gardé 30 jours |
| lancement manuel (*Actions* → *Android* → *Run workflow*) | idem |
| tag `v*` poussé | artefact **et** `bouchon-<tag>.apk` attaché à la **Release** du tag |
| lancement manuel avec l'entrée `essai` | **APK d'essai** en artefact (voir « APK d'essai ») ; refusé sur un tag |

Publier une version :

```sh
# 1. Mettre la même version dans Cargo.toml (version = "0.2.0"), commiter, pousser sur main.
# 2. Poser le tag et le pousser :
git tag v0.2.0
git push origin v0.2.0
```

La Release est créée si elle n'existe pas encore (sinon l'APK y est ajouté ou remplacé). Si le tag ne
correspond pas à la version de `Cargo.toml`, le run le signale par un avertissement.

## Télécharger l'APK sur le téléphone

- **Version publiée (le plus simple)** : sur le téléphone, ouvrir
  <https://github.com/Guiwald/bouchon/releases>, prendre la dernière Release, déplier *Assets* et toucher
  `bouchon-vX.Y.Z.apk`. Pas besoin d'être connecté : le dépôt est public.
- **Dernier build de `main`** : <https://github.com/Guiwald/bouchon/actions/workflows/android.yml>, ouvrir le
  dernier run vert, section *Artifacts*, toucher `bouchon-<version>-dev.<run>.apk`. Il faut être connecté à
  GitHub. Le fichier se télécharge directement en `.apk` (pas de zip).
- **Depuis le Mac, par câble** (dernier build vert de `main`). Ne pas utiliser `gh run download` : il prend
  l'APK pour un zip et le décompresse. On passe par l'API :

  ```sh
  RUN=$(gh run list -R Guiwald/bouchon -w android.yml -b main -s success -L 1 --json databaseId --jq '.[0].databaseId')
  ID=$(gh api "repos/Guiwald/bouchon/actions/runs/$RUN/artifacts" --jq '.artifacts[0].id')
  gh api "repos/Guiwald/bouchon/actions/artifacts/$ID/zip" > bouchon.apk   # malgré « zip », c'est bien l'APK
  ~/Library/Android/sdk/platform-tools/adb install -r bouchon.apk
  ```

## Installer

1. Ouvrir le `.apk` téléchargé (notification du navigateur, ou appli *Fichiers* → *Téléchargements*).
2. La première fois, Android bloque : « Pour votre sécurité, votre téléphone n'est pas autorisé à installer
   des applis inconnues provenant de cette source ». Toucher *Paramètres* et activer **Autoriser cette source**
   pour le navigateur (ou *Fichiers*), puis revenir et toucher *Installer*.
   (Réglage permanent : *Paramètres* → *Applis* → *Accès spécial des applis* → *Installer des applis inconnues*.)
3. Play Protect peut afficher « Appli non reconnue » : *Plus de détails* → *Installer quand même*.

**Mises à jour** : installer le nouvel APK par-dessus l'ancien. Android l'accepte si l'APK est signé avec la
**même clé** et a un `versionCode` plus grand (la CI s'en charge). Avec la clé de debug jetable, chaque build a
une clé différente : il faut d'abord désinstaller Bouchon ! (on perd alors la progression enregistrée sur le
téléphone). C'est pour éviter ça qu'il faut une vraie clé.

## Créer la clé de signature (une seule fois)

La clé prouve à Android que chaque nouvelle version vient du même auteur. **Si elle est perdue, plus aucune mise
à jour ne pourra s'installer par-dessus** : il faudra désinstaller. On la range dans
`~/.secrets-perso/bouchon/`, hors du dépôt, et on en garde une copie ailleurs (gestionnaire de mots de passe,
sauvegarde chiffrée).

```sh
mkdir -p ~/.secrets-perso/bouchon && chmod 700 ~/.secrets-perso/bouchon
cd ~/.secrets-perso/bouchon

# Magasin PKCS12 : un seul mot de passe, pour le magasin et la clé (keytool le demande deux fois).
keytool -genkeypair -v \
  -storetype PKCS12 -keystore bouchon-release.p12 \
  -alias cle-release-bouchon -keyalg RSA -keysize 4096 -validity 10000 \
  -dname "CN=Bouchon, O=Guiwald, C=FR"
chmod 600 bouchon-release.p12
```

Noter le mot de passe dans le gestionnaire de mots de passe. L'alias `cle-release-bouchon` est voulu : GitHub
masque partout la valeur des secrets, et un alias `bouchon` effacerait le nom de l'APK des journaux et des sorties
du workflow. Ensuite, les trois secrets du dépôt :

```sh
cd ~/.secrets-perso/bouchon
base64 < bouchon-release.p12 | gh secret set ANDROID_KEYSTORE_B64 -R Guiwald/bouchon   # base64 GNU ou macOS : les deux conviennent
gh secret set ANDROID_KEYSTORE_PASSWORD -R Guiwald/bouchon   # gh demande la valeur : rien dans l'historique du shell
gh secret set ANDROID_KEY_ALIAS -R Guiwald/bouchon --body cle-release-bouchon
gh secret list -R Guiwald/bouchon
```

(Un secret facultatif `ANDROID_KEY_PASSWORD` existe pour une clé dont le mot de passe diffère de celui du
magasin, cas d'un vieux magasin JKS. Inutile avec la commande ci-dessus.)

Vérifier : relancer le workflow (*Run workflow*, ou `gh workflow run android.yml -R Guiwald/bouchon`) ; le
résumé du run doit afficher **Signature : release** et une empreinte SHA-256 égale à celle-ci :

```sh
keytool -list -v -keystore ~/.secrets-perso/bouchon/bouchon-release.p12 -alias cle-release-bouchon | grep SHA256
```

Le premier APK signé avec la vraie clé ne s'installe pas par-dessus un APK de debug : désinstaller Bouchon !
une fois, puis installer. Ensuite, les mises à jour passent toutes seules.

## Tester sur l'émulateur du Mac

L'émulateur Apple Silicon fait tourner la version `arm64-v8a` de l'APK. Le GPU du Mac (`-gpu host`) est
préférable : c'est le seul rendu avec anticrénelage (MSAA).

Jusqu'à la v0.3.1, le jeu s'arrêtait au lancement avec le rendu logiciel (`-gpu swiftshader_indirect`) :
`assertion failed: cfg_count > 0` dans `egl.rs` de miniquad. Cause, vérifiée le 29/11/2026 : `sample_count: 1`
devient `EGL_SAMPLES = 1`, un minimum, et ce rendu n'a aucune configuration multi-échantillonnée. Depuis la
v0.3.2, `window_conf()` interroge EGL avant miniquad et passe à 0 (sans MSAA) dans ce cas. Le journal dit
lequel des deux : `bouchon : MSAA disponible` ou `bouchon : MSAA indisponible, rendu sans anticrénelage`.

```sh
SDK=~/Library/Android/sdk
$SDK/emulator/emulator -list-avds
$SDK/emulator/emulator -avd Pixel_8 -gpu host -read-only -no-snapshot &   # -read-only : l'AVD n'est pas modifié
$SDK/platform-tools/adb wait-for-device
$SDK/platform-tools/adb install -r bouchon.apk
$SDK/platform-tools/adb shell am start -n fr.guiwald.bouchon/.MainActivity
$SDK/platform-tools/adb logcat -d | grep -iE 'bouchon|FATAL|libc' | tail -50   # un plantage s'affiche ici
$SDK/platform-tools/adb exec-out screencap -p > capture.png
```

## Construire en local (facultatif)

Il faut le NDK (environ 1 Go, via Android Studio → *SDK Manager* → *SDK Tools* → *NDK (Side by side)* 28.2) et
la plateforme Android 36 (*SDK Platforms* → Android 16). Les **deux** cibles Rust sont nécessaires :
cargo-quad-apk construit toutes les ABI de `build_targets`, même avec `--target`. Puis :

```sh
cargo install --locked --git https://github.com/not-fl3/cargo-quad-apk \
  --rev d411c8fe1c08339e46d7dc6b40ac04ea5e3a01b6 cargo-quad-apk
rustup target add aarch64-linux-android armv7-linux-androideabi
export ANDROID_HOME=~/Library/Android/sdk NDK_HOME=~/Library/Android/sdk/ndk/28.2.13676358
cargo quad-apk build --release   # → target/android-artifacts/release/apk/bouchon.apk (clé de debug locale)
```

Sans `assets/sous_licence/lets_start.ogg`, l'APK local a le thème des menus synthétisé (avertissement de
`build.rs`). Pour avoir « Let's Start », copier le fichier depuis un clone du dépôt privé (voir
`assets/sous_licence/LISEZMOI.md`).

## APK d'essai

Un APK d'essai s'installe à côté du vrai jeu : autre nom de paquet, autre nom affiché, sa propre sauvegarde.
Règle : **tout APK d'essai a sa propre icône**, celle du jeu avec, en bas à droite, un petit badge au symbole
de son thème (une croche pour la musique, une borne kilométrique pour la Tournée…). Sur le téléphone, on le
distingue du vrai jeu d'un coup d'œil.

Cette icône est générée par `outils/apk_essai/icone.py`, lancé depuis la racine du dépôt. L'outil copie
`android/res` dans un dossier sous `target/` et pose le badge sur toutes les images de l'icône (icône
adaptative, icône à thème d'Android 13+, icônes héritées). `android/res` ne change pas.

```sh
python3 outils/apk_essai/icone.py musique target/essai/res-musique    # thèmes : --liste
python3 outils/apk_essai/icone.py --apercu target/essai/apercu_icones.png   # vrai jeu et essais côte à côte
```

Le script de l'essai fait pointer `res = "target/essai/res-<essai>"` dans `Cargo.toml` le temps de la
construction, comme `package_name` et `label`, puis remet `Cargo.toml` tel quel. Nouveau thème : une fonction
de dessin dans `icone.py`, inscrite dans `THEMES`.

Dans cette branche, c'est `outils/apk_essai/preparer.sh <essai> <icône>` qui fait tout cela (paquet
`fr.guiwald.<essai>.bouchon`, nom « Bouchon ! <essai> », icône dans `target/essai/res-<essai>`, chaque
remplacement vérifié par `grep -q`). Il donne aussi les variables lues à la compilation :
`BOUCHON_ANDROID_FILES` (le dossier de sauvegarde, `src/save.rs`) et `BOUCHON_ESSAI` (« essai <essai> » sous le
numéro de version de l'accueil, `src/main.rs`). Deux façons de s'en servir :

- **Par la CI**, signé avec la clé de release : il se met à jour par-dessus l'essai précédent. Le workflow
  modifie `Cargo.toml` dans sa copie de travail jetable.

  ```sh
  git push origin <branche>
  gh workflow run android.yml --ref <branche> -f essai=menus -f icone=musique
  ```

  L'APK `bouchon-<essai>-<version>-dev.<run>.apk` est l'artefact du run.
- **En local**, signé avec la clé de debug du Mac : `outils/apk_essai/apk.sh menus musique` →
  `target/essai/bouchon-menus.apk`. `Cargo.toml` est remis tel quel à la fin.

## Dépannage

- **« Application non installée » / « conflit avec un paquet existant »** : la version installée est signée avec
  une autre clé (typiquement un APK de debug). Désinstaller Bouchon !, puis réinstaller.
- **Le jeu s'ouvre puis se ferme** : brancher le téléphone (ou l'émulateur) et lire le journal des plantages,
  `adb logcat -d -b crash`, puis `adb logcat -d | grep -E 'SAPP|quad-snd|bouchon|FATAL|panicked'`. Sans
  ordinateur : options de développement → *Prendre un rapport de bug* (le zip contient le même journal). Repères :
  - `quad-snd: sortie audio indisponible (…)` : la sortie audio ne s'ouvre pas, le jeu tourne sans son (v0.3.2+) ;
  - `bouchon : MSAA …` : la configuration graphique choisie au démarrage (v0.3.2+) ;
  - `SIGSEGV … null pointer dereference` sur le thread audio : le plantage audio corrigé en v0.3.2 ;
  - `assertion failed: cfg_count > 0` : le plantage EGL corrigé en v0.3.2 ;
  - `Bouchon : activité recréée dans le même processus : relance dans un processus neuf` : un changement de
    configuration, intercepté (voir ci-dessous) ; le jeu repart comme au lancement, ce n'est pas un plantage ;
  - `Scudo ERROR: invalid chunk state when deallocating` ou `assertion failed: THREAD_ID.unwrap() == …` : le
    plantage de l'activité recréée, d'avant ce correctif.
- **Quand Android recrée l'activité** (passage en mode nuit, taille de police, langue, clavier physique…
  pendant que le jeu tourne), le jeu se relance dans un processus neuf et repart comme au lancement (au menu,
  ou au tutoriel s'il n'a pas encore été vu ; la progression est gardée) : c'est voulu.
  miniquad 0.4 ne sait pas redémarrer dans le même processus (il relance `main()` sur un nouveau thread, et
  macroquad détruit son ancien contexte de travers : double libération, `Arc<GlPipelineGuarded>::drop_slow`), et
  cargo-quad-apk ne déclare que `orientation|keyboardHidden|screenSize` dans `android:configChanges`, sans
  réglage pour en ajouter. Le garde-fou est dans `android/main_activity_inject.java` (branché par `quad.toml`) :
  au second `onCreate` d'un même processus, l'activité relance l'appli puis termine l'ancien processus. Avant
  lui, chaque changement plantait le jeu (`Scudo ERROR`, vérifié le 02/12/2026 sur l'émulateur Android 17).
  Jusqu'à la v0.3.1, c'était le thread audio qui paniquait le premier (`RecvError` dans `opensles_snd.rs`).
- **Le run échoue à « Compiler l'APK »** après une mise à jour de dépendance : vérifier la version minimale de
  Rust demandée (`rust-version`) et monter `RUST_TOOLCHAIN` dans le workflow si besoin.
- **Le dernier segment de `package_name`** (`bouchon`) doit rester égal au nom du binaire Cargo : cargo-quad-apk
  en tire le nom de la bibliothèque native chargée au lancement.
