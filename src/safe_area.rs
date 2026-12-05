//! Keeps the UI inside the part of the screen that is safe to draw on.
//!
//! On phones the game draws edge to edge: under Android's display cutout and
//! rounded corners, and under the iPhone's notch or Dynamic Island and home
//! indicator. Each platform measures the safe area into [`SafeAreaPx`], and
//! every [`SafeAreaRoot`] is laid out inside it. Elsewhere the whole window
//! is safe and roots are left as they are.

use bevy::prelude::*;

/// A full-screen UI root that should stay inside the safe area.
#[derive(Component, Clone, Default)]
pub struct SafeAreaRoot;

pub struct SafeAreaPlugin;

impl Plugin for SafeAreaPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        app.init_resource::<SafeAreaPx>()
            .init_resource::<AppliedInsets>()
            .add_systems(
                PostUpdate,
                (platform::measure, fit_roots)
                    .chain()
                    .before(bevy::ui::UiSystems::Layout),
            );
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let _ = app;
    }
}

/// The distance from each edge of the window (left, top, right, bottom) to
/// the safe area, in physical pixels.
#[cfg_attr(
    not(any(target_os = "android", target_os = "ios")),
    expect(dead_code, reason = "only phones have a safe area")
)]
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
struct SafeAreaPx([f32; 4]);

/// The safe area as last applied to the roots, in UI pixels.
#[cfg_attr(
    not(any(target_os = "android", target_os = "ios")),
    expect(dead_code, reason = "only phones have a safe area")
)]
#[derive(Resource, Default, Clone, Copy, PartialEq)]
struct AppliedInsets([f32; 4]);

/// Lays every [`SafeAreaRoot`] out inside the safe area.
#[cfg_attr(
    not(any(target_os = "android", target_os = "ios")),
    expect(dead_code, reason = "only phones have a safe area")
)]
fn fit_roots(
    safe_area: Res<SafeAreaPx>,
    mut applied: ResMut<AppliedInsets>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Res<bevy::ui::UiScale>,
    mut roots: Query<(Ref<SafeAreaRoot>, &mut Node)>,
) {
    // `Val::Px` is scaled by the window's scale factor and by `UiScale`.
    let pixels_per_unit = window.scale_factor() * ui_scale.0;
    if pixels_per_unit <= 0. {
        return;
    }
    let insets = AppliedInsets(safe_area.0.map(|px| px.max(0.) / pixels_per_unit));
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

/// Android: `MainActivity` measures the display cutout and the rounded
/// corners, and hands them over through a JNI call (`setSafeArea`).
#[cfg(target_os = "android")]
mod platform {
    use std::{
        ffi::c_void,
        sync::atomic::{AtomicI32, Ordering},
    };

    use bevy::prelude::*;

    use super::SafeAreaPx;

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

    pub fn measure(mut safe_area: ResMut<SafeAreaPx>) {
        let measured = SafeAreaPx(
            SAFE_AREA
                .each_ref()
                .map(|slot| slot.load(Ordering::Relaxed) as f32),
        );
        safe_area.set_if_neq(measured);
    }
}

/// iOS: winit reports the window's safe area (`safeAreaInsets`) as its
/// "inner" rectangle, and the whole screen as its "outer" one.
#[cfg(target_os = "ios")]
mod platform {
    use bevy::{
        ecs::system::NonSendMarker, prelude::*, window::PrimaryWindow, winit::WINIT_WINDOWS,
    };

    use super::SafeAreaPx;

    /// Runs on the main thread, where UIKit's window lives.
    pub fn measure(
        _: NonSendMarker,
        window: Single<Entity, With<PrimaryWindow>>,
        mut safe_area: ResMut<SafeAreaPx>,
    ) {
        let measured = WINIT_WINDOWS.with_borrow(|windows| {
            let window = windows.get_window(*window)?;
            let inner = window.inner_position().ok()?;
            let outer = window.outer_position().ok()?;
            let (inner_size, outer_size) = (window.inner_size(), window.outer_size());
            let left = (inner.x - outer.x) as f32;
            let top = (inner.y - outer.y) as f32;
            let right = outer_size.width as f32 - inner_size.width as f32 - left;
            let bottom = outer_size.height as f32 - inner_size.height as f32 - top;
            Some(SafeAreaPx([left, top, right, bottom]))
        });
        if let Some(measured) = measured {
            safe_area.set_if_neq(measured);
        }
    }
}
