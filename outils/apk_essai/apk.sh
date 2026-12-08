#!/bin/bash
# Construit en local un APK d'essai (outils/apk_essai/preparer.sh) : paquet, nom, icône et sauvegarde à part,
# signé avec la clé de debug locale (~/.android/debug.keystore). Aucun secret, rien de publié. Cargo.toml est
# remis tel quel à la fin. La CI fait de même avec l'entrée `essai` du workflow Android, signée avec la clé de
# release.
#
# outils/apk_essai/apk.sh <essai> <thème de l'icône>   → target/essai/bouchon-<essai>.apk
# Il faut le NDK et cargo-quad-apk (docs/android.md, « Construire en local »), python3 et Pillow. Sans
# assets/sous_licence/lets_start.ogg, l'APK a le thème des menus synthétisé (BOUCHON_MUSIQUE_EXIGEE=1 l'interdit).
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -eq 2 ] || { echo "usage : $0 <essai> <thème de l'icône>" >&2; exit 2; }
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
export NDK_HOME="${NDK_HOME:-$ANDROID_HOME/ndk/28.2.13676358}"
# La plateforme demandée par Cargo.toml (android_version) manque-t-elle ? Un miroir du SDK dans target/, où elle
# pointe vers la plateforme installée la plus récente. Le SDK lui-même n'est pas modifié.
PLAT=$(sed -n 's/^android_version = \([0-9]*\)/\1/p' Cargo.toml)
if [ ! -f "$ANDROID_HOME/platforms/android-$PLAT/android.jar" ]; then
  REAL="$ANDROID_HOME"
  MIRROR="$PWD/target/sdk-miroir"
  rm -rf "$MIRROR" && mkdir -p "$MIRROR/platforms"
  for d in "$REAL"/*; do [ "$(basename "$d")" = platforms ] || ln -s "$d" "$MIRROR/$(basename "$d")"; done
  for d in "$REAL"/platforms/*; do ln -s "$d" "$MIRROR/platforms/$(basename "$d")"; done
  INSTALLED=$(ls -d "$REAL"/platforms/android-* | sort -V | tail -n 1)
  ln -s "$INSTALLED" "$MIRROR/platforms/android-$PLAT"
  echo "android-$PLAT absente : miroir du SDK, android-$PLAT → $(basename "$INSTALLED")"
  export ANDROID_HOME="$MIRROR"
fi
mkdir -p target/essai
cp Cargo.toml target/essai/Cargo.toml.avant-apk
trap 'mv target/essai/Cargo.toml.avant-apk Cargo.toml' EXIT
VARS=$(outils/apk_essai/preparer.sh "$1" "$2")
env $VARS cargo quad-apk build --release
cp target/android-artifacts/release/apk/bouchon.apk "target/essai/bouchon-$1.apk"
echo "target/essai/bouchon-$1.apk"
