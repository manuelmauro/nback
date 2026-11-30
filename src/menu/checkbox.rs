use bevy::{
    prelude::*,
    ui::Checked,
    ui_widgets::{Checkbox, ValueChange},
};

use crate::{game::settings::GameSettings, theme};

/// Which settings field this checkbox controls.
#[derive(Component, Clone, Default)]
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

/// Writes a toggled checkbox back to the game settings and updates its
/// [`Checked`] state.
pub fn on_checkbox_change(
    change: On<ValueChange<bool>>,
    actions: Query<&CheckboxAction, With<Checkbox>>,
    mut settings: ResMut<GameSettings>,
    mut commands: Commands,
) {
    let Ok(action) = actions.get(change.source) else {
        return;
    };
    let checked = change.value;
    match action {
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

pub fn on_checked_insert(insert: On<Insert<Checked>>, mut colors: CheckboxColors) {
    colors.apply(insert.entity, true);
}

pub fn on_checked_remove(remove: On<Remove<Checked>>, mut colors: CheckboxColors) {
    colors.apply(remove.entity, false);
}

/// Background and check-mark colors for a checkbox in either state.
pub fn checkbox_colors(checked: bool) -> (Color, Color) {
    if checked {
        (theme::ACCENT, theme::BG)
    } else {
        (theme::SURFACE, Color::NONE)
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct CheckboxColors<'w, 's> {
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
