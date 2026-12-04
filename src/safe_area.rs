//! Keeps the UI inside the part of the screen that is safe to draw on.
//!
//! On Android the game draws edge to edge, under the display cutout and the
//! rounded corners of the screen. `MainActivity` measures the safe area and
//! hands it over through a JNI call (`setSafeArea`);
//! every [`SafeAreaRoot`] is then laid out inside it. Elsewhere the whole
//! window is safe and roots are left as they are.

use bevy::prelude::*;

/// A full-screen UI root that should stay inside the safe area.
#[derive(Component, Clone, Default)]
pub struct SafeAreaRoot;

pub struct SafeAreaPlugin;

impl Plugin for SafeAreaPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_os = "android")]
        app.init_resource::<android::Insets>().add_systems(
            PostUpdate,
            android::fit_roots.before(bevy::ui::UiSystems::Layout),
        );
        #[cfg(not(target_os = "android"))]
        let _ = app;
    }
}

#[cfg(target_os = "android")]
mod android {
    use std::{
        ffi::c_void,
        sync::atomic::{AtomicI32, Ordering},
    };

    use bevy::{prelude::*, ui::UiScale, window::PrimaryWindow};

    use super::SafeAreaRoot;

    /// The latest safe area from Java: left, top, right, bottom, in physical
    /// pixels from each edge.
    static SAFE_AREA: [AtomicI32; 4] = [const { AtomicI32::new(0) }; 4];

    /// `MainActivity.setSafeArea(int, int, int, int)`, called on the Android
    /// UI thread whenever the window's insets change.
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_nutsandbolts_nback_MainActivity_setSafeArea(
        _env: *mut c_void,
        _class: *mut c_void,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    ) {
        for (slot, value) in SAFE_AREA.iter().zip([left, top, right, bottom]) {
            slot.store(value.max(0), Ordering::Relaxed);
        }
    }

    /// The safe area as last applied, in UI pixels.
    #[derive(Resource, Default, PartialEq, Clone, Copy)]
    pub struct Insets([f32; 4]);

    /// Lays every [`SafeAreaRoot`] out inside the safe area.
    pub fn fit_roots(
        mut applied: ResMut<Insets>,
        window: Single<&Window, With<PrimaryWindow>>,
        ui_scale: Res<UiScale>,
        mut roots: Query<(Ref<SafeAreaRoot>, &mut Node)>,
    ) {
        // `Val::Px` is scaled by the window's scale factor and by `UiScale`.
        let pixels_per_unit = window.scale_factor() * ui_scale.0;
        if pixels_per_unit <= 0. {
            return;
        }
        let insets = Insets(
            SAFE_AREA
                .each_ref()
                .map(|slot| slot.load(Ordering::Relaxed) as f32 / pixels_per_unit),
        );
        let changed = insets != *applied;
        if changed {
            info!(
                "safe area insets (left, top, right, bottom): {:?}",
                insets.0
            );
        }
        *applied = insets;

        let [left, top, right, bottom] = insets.0;
        for (root, mut node) in &mut roots {
            if !changed && !root.is_added() {
                continue;
            }
            node.position_type = PositionType::Absolute;
            node.left = px(left);
            node.top = px(top);
            node.right = px(right);
            node.bottom = px(bottom);
            node.width = Val::Auto;
            node.height = Val::Auto;
        }
    }
}
