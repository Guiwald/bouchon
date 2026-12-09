#!/bin/bash
# Prépare la construction d'un APK d'essai, qui s'installe À CÔTÉ du jeu publié (fr.guiwald.bouchon), sans
# toucher à sa sauvegarde :
# - paquet fr.guiwald.<essai>.bouchon, nom affiché « Bouchon ! <essai> » ;
# - l'icône du jeu avec le badge du thème <icône> (outils/apk_essai/icone.py), dans .essai/res-<essai> : hors de
#   target/, que le cache de compilation de la CI peut remplacer ;
#   android/res ne change pas ;
# - sa propre sauvegarde, et « essai <essai> » sous le numéro de version de l'accueil : les variables
#   BOUCHON_ANDROID_FILES et BOUCHON_ESSAI, lues à la compilation (src/save.rs, src/main.rs).
#
# Change Cargo.toml (package_name, label, res) : le workflow Android (entrée `essai`) le fait dans sa copie de
# travail jetable ; en local, outils/apk_essai/apk.sh remet le fichier tel quel après la construction.
# Écrit sur la sortie standard les variables à poser pour la construction (VAR=valeur, une par ligne).
#
# Usage : outils/apk_essai/preparer.sh <essai> <thème de l'icône>     (ex. : menus musique)
# Il faut python3 et Pillow.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -eq 2 ] || { echo "usage : $0 <essai> <thème de l'icône>" >&2; exit 2; }
ESSAI="$1"
THEME="$2"
# Le dernier segment du paquet doit rester « bouchon » (le nom de la bibliothèque native) : l'essai va au milieu.
[[ "$ESSAI" =~ ^[a-z][a-z0-9]{1,15}$ ]] || { echo "nom d'essai invalide : « $ESSAI » (minuscules et chiffres)" >&2; exit 1; }
PKG="fr.guiwald.$ESSAI.bouchon"
RES=".essai/res-$ESSAI"
mkdir -p .essai
python3 outils/apk_essai/icone.py "$THEME" "$RES" >&2
sed -i.tmp -e "s/^package_name = \"fr.guiwald.bouchon\"/package_name = \"$PKG\"/" \
  -e "s/^label = \"Bouchon !\"/label = \"Bouchon ! $ESSAI\"/" \
  -e "s|^res = \"android/res\"|res = \"$RES\"|" Cargo.toml
rm -f Cargo.toml.tmp
grep -q "^package_name = \"$PKG\"" Cargo.toml
grep -q "^label = \"Bouchon ! $ESSAI\"" Cargo.toml
grep -q "^res = \"$RES\"" Cargo.toml
echo "APK d'essai : paquet $PKG, « Bouchon ! $ESSAI », icône $THEME ($RES)" >&2
echo "BOUCHON_ANDROID_FILES=/data/data/$PKG/files"
echo "BOUCHON_ESSAI=$ESSAI"
