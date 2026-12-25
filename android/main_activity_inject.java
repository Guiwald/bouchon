// Ajouts à l'activité Android de miniquad (lus par cargo-quad-apk via quad.toml, à la racine du dépôt).
//
// Les touches de volume : miniquad (QuadSurface.onKey) renvoie « vrai » pour toutes les touches, si bien que
// le système ne recevait jamais VOLUME_UP, VOLUME_DOWN ni VOLUME_MUTE : impossible de régler le son en jeu.
// L'activité les laisse maintenant au système (PhoneWindow règle alors le volume), sans les passer au jeu ;
// et les touches règlent le volume des médias (celui du jeu), même quand aucun son ne joue.
//
// L'activité recréée : quand Android recrée l'activité dans le même processus (mode sombre, langue, taille du
// texte… : le manifeste de cargo-quad-apk ne déclare que orientation|keyboardHidden|screenSize), miniquad
// relance main() sur un nouveau thread, et macroquad détruit alors son ancien contexte global de travers
// (double libération : « Scudo ERROR: invalid chunk state », plantage). Le jeu repartirait de toute façon de
// zéro : au second onCreate d'un même processus, on relance l'appli dans un processus neuf, avant que le
// nouveau thread du jeu ne démarre (il attend la surface, créée après onCreate). Intent et Log sont déjà
// importés par le MainActivity.java de miniquad. Même correctif que dans Notoca.

//% IMPORTS

import android.media.AudioManager;

//% END

//% MAIN_ACTIVITY_BODY

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        int k = event.getKeyCode();
        if (k == KeyEvent.KEYCODE_VOLUME_UP || k == KeyEvent.KEYCODE_VOLUME_DOWN || k == KeyEvent.KEYCODE_VOLUME_MUTE) {
            return false;
        }
        return super.dispatchKeyEvent(event);
    }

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
        setVolumeControlStream(AudioManager.STREAM_MUSIC);

//% END
