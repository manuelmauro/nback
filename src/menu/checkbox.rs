use bevy::{
    prelude::*,
    ui::Checked,
    ui_widgets::{ActivateOnPress, Checkbox, ValueChange},
};

use crate::{game::settings::GameSettings, theme};

/// Which settings field a [`CueCheckbox`] controls.
#[derive(Clone, Default)]
pub enum CheckboxAction {
    #[default]
    Position,
    Color,
    Shape,
    Sound,
}

/// Marker for the inner check indicator node.
#[derive(Component, Clone, Default)]
pub struct CheckMark;

/// Checkbox toggling one cue type in the game settings.
#[derive(SceneComponent, Clone, Default)]
#[scene(CueCheckboxProps)]
pub struct CueCheckbox {
    pub cue: CheckboxAction,
}

#[derive(Default)]
pub struct CueCheckboxProps {
    pub checked: bool,
}

impl CueCheckbox {
    fn scene(props: CueCheckboxProps) -> impl Scene {
        let (bg, mark_color) = checkbox_colors(props.checked);
        let checked = props.checked.then_some(bsn! { Checked });
        bsn! {
            @theme::interactive()
            Checkbox
            ActivateOnPress
            @{checked}
            on(on_checkbox_change)
            on(on_checked_insert)
            on(on_checked_remove)
            Node {
                width: px(36),
                height: px(36),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(theme::RADIUS_SM),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            BorderColor::all(theme::BORDER)
            BackgroundColor(bg)
            Children [
                Node {
                    width: px(16),
                    height: px(16),
                    border_radius: BorderRadius::all(theme::RADIUS_SM),
                }
                BackgroundColor(mark_color)
                CheckMark
            ]
        }
    }
}

/// Writes a toggled checkbox back to the game settings and updates its
/// [`Checked`] state.
fn on_checkbox_change(
    change: On<ValueChange<bool>>,
    checkboxes: Query<&CueCheckbox>,
    mut settings: ResMut<GameSettings>,
    mut commands: Commands,
) {
    let Ok(checkbox) = checkboxes.get(change.source) else {
        return;
    };
    let checked = change.value;
    match checkbox.cue {
        CheckboxAction::Position => settings.position = checked,
        CheckboxAction::Color => settings.color = checked,
        CheckboxAction::Shape => settings.shape = checked,
        CheckboxAction::Sound => settings.sound = checked,
    }
    if checked {
        commands.entity(change.source).insert(Checked);
    } else {
        commands.entity(change.source).remove::<Checked>();
    }
}

fn on_checked_insert(insert: On<Insert<Checked>>, mut colors: CheckboxColors) {
    colors.apply(insert.entity, true);
}

fn on_checked_remove(remove: On<Remove<Checked>>, mut colors: CheckboxColors) {
    colors.apply(remove.entity, false);
}

/// Background and check-mark colors for a checkbox in either state.
fn checkbox_colors(checked: bool) -> (Color, Color) {
    if checked {
        (theme::ACCENT, theme::BG)
    } else {
        (theme::SURFACE, Color::NONE)
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct CheckboxColors<'w, 's> {
    boxes: Query<'w, 's, (&'static mut BackgroundColor, &'static Children), With<Checkbox>>,
    marks: Query<'w, 's, &'static mut BackgroundColor, (With<CheckMark>, Without<Checkbox>)>,
}

impl CheckboxColors<'_, '_> {
    fn apply(&mut self, entity: Entity, checked: bool) {
        let (fill, mark) = checkbox_colors(checked);
        let Ok((mut bg, children)) = self.boxes.get_mut(entity) else {
            return;
        };
        bg.0 = fill;
        for child in children.iter() {
            if let Ok(mut mark_bg) = self.marks.get_mut(child) {
                mark_bg.0 = mark;
            }
        }
    }
}
