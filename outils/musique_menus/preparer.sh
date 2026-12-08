#!/bin/bash
# Prépare « Let's Start », le thème des menus sous licence, à partir du fichier acheté (GameDev Market, bundle
# Humble « Epic RPG Audio »). Repris de l'essai du 03/12/2026 (outils/musique_essai/preparer.sh, branche
# musique-accueil), pour ce seul morceau.
#
# - Le fichier d'origine porte aussi une image Theora, que le décodeur du jeu refuse en plantant : seule la piste
#   Vorbis est gardée, SANS réencodage, et sa longueur est vérifiée à l'échantillon près (la boucle reste exacte).
# - Le volume perçu (loudnorm de ffmpeg, EBU R128) est comparé à celui du thème synthétisé que Let's Start
#   remplace : l'écart est le gain à mettre dans LETS_START_GAIN_DB (src/sfx.rs). Aucun gain n'est cuit dans le
#   fichier.
#
# LICENCE : le fichier ne doit JAMAIS être commité dans ce dépôt, qui est public. Il va dans le dépôt privé
# Guiwald/assets-jeux (bouchon/musique/lets_start.ogg), d'où la CI le prend (assets/sous_licence/LISEZMOI.md).
#
# Usage : outils/musique_menus/preparer.sh <DanielNunez_LetsStart_Looped.ogg> [sortie.ogg]
#   sortie par défaut : assets/sous_licence/lets_start.ogg (ignoré par git)
# Il faut ffmpeg et rustc.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage : $0 <DanielNunez_LetsStart_Looped.ogg> [sortie.ogg]" >&2; exit 2; }
SRC="$1"
OUT="${2:-assets/sous_licence/lets_start.ogg}"
[ -f "$SRC" ] || { echo "Fichier introuvable : $SRC" >&2; exit 1; }
mkdir -p "$(dirname "$OUT")"
# Garde-fou : dans ce dépôt, la sortie doit être ignorée par git.
case "$(cd "$(dirname "$OUT")" && pwd)" in
  "$PWD"*) git check-ignore -q "$OUT" || { echo "$OUT n'est pas ignoré par git : arrêt (licence)" >&2; exit 1; } ;;
esac
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# « LUFS crête » d'un fichier : volume perçu intégré et crête vraie (dBTP). $2 : filtres placés avant la mesure.
mesure() {
  ffmpeg -hide_banner -nostats -i "$1" -map 0:a:0 -af "${2:-}loudnorm=print_format=json" -f null - 2>&1 |
    sed -n -e 's/.*"input_i" : "\(.*\)".*/\1/p' -e 's/.*"input_tp" : "\(.*\)".*/\1/p' | paste -sd' ' -
}

# La cible : le thème synthétisé, tel que le jeu le joue (son mono, recopié sur les deux voies).
rustc --edition 2021 -O -o "$TMP/theme_wav" outils/musique_menus/theme_wav.rs
"$TMP/theme_wav" "$TMP/theme.wav" >/dev/null
read -r CIBLE CIBLE_TP <<<"$(mesure "$TMP/theme.wav" "pan=stereo|c0=c0|c1=c0,")"

ffmpeg -hide_banner -loglevel error -y -i "$SRC" -map 0:a:0 -c:a copy -map_metadata -1 "$TMP/lets_start.ogg"
AVANT=$(ffprobe -v error -select_streams a:0 -show_entries stream=duration_ts -of csv=p=0 "$SRC")
APRES=$(ffprobe -v error -select_streams a:0 -show_entries stream=duration_ts -of csv=p=0 "$TMP/lets_start.ogg")
[ "$AVANT" = "$APRES" ] || { echo "la longueur a changé ($AVANT → $APRES échantillons)" >&2; exit 1; }
INFO=$(ffprobe -v error -show_entries stream=codec_name,sample_rate,channels -of csv=p=0 "$TMP/lets_start.ogg")
[ "$INFO" = "vorbis,44100,2" ] || { echo "flux inattendu ($INFO)" >&2; exit 1; }
read -r I TP <<<"$(mesure "$TMP/lets_start.ogg")"
GAIN=$(awk "BEGIN { printf \"%.2f\", $CIBLE - ($I) }")
mv "$TMP/lets_start.ogg" "$OUT"
echo "Thème synthétisé : $CIBLE LUFS (crête $CIBLE_TP dBTP)"
echo "Let's Start      : $I LUFS (crête $TP dBTP), $APRES trames"
echo "→ $OUT ($(( $(wc -c <"$OUT") / 1024 )) Ko), SHA-256 $(shasum -a 256 "$OUT" | cut -d' ' -f1)"
echo "Gain à mettre dans LETS_START_GAIN_DB (src/sfx.rs) : $GAIN dB ; trames attendues par tests/lets_start.rs : $APRES"
