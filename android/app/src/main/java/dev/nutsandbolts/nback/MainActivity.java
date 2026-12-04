package dev.nutsandbolts.nback;

import android.app.NativeActivity;
import android.os.Build;
import android.os.Bundle;
import android.view.DisplayCutout;
import android.view.RoundedCorner;
import android.view.View;
import android.view.WindowInsets;

/** Runs the Rust game (`libnback_app.so`) full screen. */
public class MainActivity extends NativeActivity {
    static {
        System.loadLibrary("nback_app");
    }

    /**
     * Hands the game the screen's safe area, in pixels from each edge
     * (see `safe_area.rs`).
     */
    private static native void setSafeArea(int left, int top, int right, int bottom);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            updateSafeArea(insets);
            return view.onApplyWindowInsets(insets);
        });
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
            WindowInsets insets = getWindow().getDecorView().getRootWindowInsets();
            if (insets != null) {
                updateSafeArea(insets);
            }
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

    /**
     * The game draws edge to edge, so keep its UI clear of the display
     * cutout and of the screen's rounded corners.
     */
    private static void updateSafeArea(WindowInsets insets) {
        int left = 0, top = 0, right = 0, bottom = 0;
        if (Build.VERSION.SDK_INT >= 28) {
            DisplayCutout cutout = insets.getDisplayCutout();
            if (cutout != null) {
                left = cutout.getSafeInsetLeft();
                top = cutout.getSafeInsetTop();
                right = cutout.getSafeInsetRight();
                bottom = cutout.getSafeInsetBottom();
            }
        }
        if (Build.VERSION.SDK_INT >= 31) {
            int topLeft = cornerInset(insets.getRoundedCorner(RoundedCorner.POSITION_TOP_LEFT));
            int topRight = cornerInset(insets.getRoundedCorner(RoundedCorner.POSITION_TOP_RIGHT));
            int bottomLeft = cornerInset(insets.getRoundedCorner(RoundedCorner.POSITION_BOTTOM_LEFT));
            int bottomRight = cornerInset(insets.getRoundedCorner(RoundedCorner.POSITION_BOTTOM_RIGHT));
            left = Math.max(left, Math.max(topLeft, bottomLeft));
            top = Math.max(top, Math.max(topLeft, topRight));
            right = Math.max(right, Math.max(topRight, bottomRight));
            bottom = Math.max(bottom, Math.max(bottomLeft, bottomRight));
        }
        setSafeArea(left, top, right, bottom);
    }

    /**
     * How far from both edges a rectangle's corner must sit to clear a
     * rounded screen corner: where the arc crosses the diagonal.
     */
    private static int cornerInset(RoundedCorner corner) {
        if (corner == null) {
            return 0;
        }
        return (int) Math.ceil(corner.getRadius() * (1 - Math.sqrt(0.5)));
    }
}
