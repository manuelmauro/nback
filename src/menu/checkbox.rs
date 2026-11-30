use bevy::{prelude::*, ui::Pressed, ui_widgets::Button};

use crate::{game::settings::GameSettings, theme};

#[derive(Component, Clone, Default)]
pub struct Checkbox {
    pub checked: bool,
}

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

type CheckboxQuery<'w> = (
    &'w mut BackgroundColor,
    &'w mut Checkbox,
    &'w CheckboxAction,
    &'w Children,
);

pub fn checkbox_system(
    mut settings: ResMut<GameSettings>,
    mut query: Query<CheckboxQuery, (Added<Pressed>, With<Button>)>,
    mut check_marks: Query<&mut BackgroundColor, (With<CheckMark>, Without<Button>)>,
) {
    for (mut color, mut checkbox, action, children) in &mut query {
        {
            checkbox.checked = !checkbox.checked;
            *color = if checkbox.checked {
                theme::ACCENT
            } else {
                theme::SURFACE
            }
            .into();

            // Toggle check-mark visibility
            for child in children.iter() {
                if let Ok(mut bg) = check_marks.get_mut(child) {
                    bg.0 = if checkbox.checked {
                        theme::BG
                    } else {
                        Color::NONE
                    };
                }
            }

            match action {
                CheckboxAction::Position => settings.position = checkbox.checked,
                CheckboxAction::Color => settings.color = checkbox.checked,
                CheckboxAction::Shape => settings.shape = checkbox.checked,
                CheckboxAction::Sound => settings.sound = checkbox.checked,
            }
        }
    }
}
