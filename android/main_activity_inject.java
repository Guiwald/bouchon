// Ajouts à l'activité Android de miniquad (lus par cargo-quad-apk via quad.toml, à la racine du dépôt).
//
// L'activité recréée : quand Android recrée l'activité dans le même processus (mode sombre, langue, taille du
// texte… : le manifeste de cargo-quad-apk ne déclare que orientation|keyboardHidden|screenSize), miniquad
// relance main() sur un nouveau thread, et macroquad détruit alors son ancien contexte global de travers
// (double libération : « Scudo ERROR: invalid chunk state », plantage). Le jeu repartirait de toute façon de
// zéro : au second onCreate d'un même processus, on relance l'appli dans un processus neuf, avant que le
// nouveau thread du jeu ne démarre (il attend la surface, créée après onCreate). Intent et Log sont déjà
// importés par le MainActivity.java de miniquad. Même correctif que dans Notoca.

//% MAIN_ACTIVITY_BODY

    // Vrai dès que l'activité a été créée une fois dans ce processus.
    private static boolean bouchonDejaCreee = false;

//% END

//% MAIN_ACTIVITY_ON_CREATE

        if (bouchonDejaCreee) {
            Log.w("Bouchon", "activité recréée dans le même processus : relance dans un processus neuf");
            startActivity(Intent.makeRestartActivityTask(getComponentName()));
            android.os.Process.killProcess(android.os.Process.myPid());
        }
        bouchonDejaCreee = true;

//% END
