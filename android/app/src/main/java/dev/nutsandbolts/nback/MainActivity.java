package dev.nutsandbolts.nback;

import android.app.NativeActivity;
import android.view.View;

/** Runs the Rust game (`libnback_app.so`) full screen. */
public class MainActivity extends NativeActivity {
    static {
        System.loadLibrary("nback_app");
    }

    /**
     * Ends the process when the activity goes away, e.g. after the Back
     * gesture. `NativeActivity.onDestroy` would wait for the game's thread to
     * finish, but winit doesn't forward `onDestroy` to the game, so it never
     * does: the main thread stays blocked, and reopening the app only shows
     * the splash screen. Settings and scores are already saved by then.
     */
    @Override
    protected void onDestroy() {
        if (isFinishing()) {
            System.exit(0);
        }
        super.onDestroy();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemUi();
        }
    }

    private void hideSystemUi() {
        getWindow().getDecorView().setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_FULLSCREEN);
    }
}
