use bevy::{
    prelude::*,
    ui::Checked,
    ui_widgets::{ActivateOnPress, Checkbox, ValueChange},
};

use crate::{nback::Channel, settings::GameSettings, theme};

/// Marker for the check indicator inside a toggle.
#[derive(Component, Clone, Default)]
pub struct CheckMark;

/// A row toggling one stimulus channel in the game settings: a check box
/// and the channel's name, lit mint while the channel is on.
#[derive(SceneComponent, Clone, Default)]
#[scene(CueCheckboxProps)]
pub struct CueCheckbox {
    pub channel: Channel,
}

#[derive(Default)]
pub struct CueCheckboxProps {
    pub checked: bool,
    pub label: String,
}

impl CueCheckbox {
    fn scene(props: CueCheckboxProps) -> impl Scene {
        let skin = toggle_skin(props.checked);
        let (box_edge, mark) = mark_colors(props.checked);
        let checked = props.checked.then_some(bsn! { Checked });
        let label = props.label;
        let text = skin.idle.text;
        bsn! {
            @theme::interactive()
            @theme::skinned(skin)
            Checkbox
            ActivateOnPress
            @{checked}
            on(on_checkbox_change)
            on(on_checked_insert)
            on(on_checked_remove)
            Node {
                height: px(52),
                padding: UiRect::horizontal(px(16)),
                column_gap: px(14),
                border: UiRect::new(px(3), px(1), px(1), px(1)),
                align_items: AlignItems::Center,
            }
            Children [
                Node {
                    width: px(20),
                    height: px(20),
                    border: UiRect::all(px(1)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                }
                BorderColor::all(box_edge)
                Children [
                    Node { width: px(10), height: px(10) }
                    BackgroundColor(mark)
                    CheckMark
                ]
                --
                @theme::display(label, theme::FONT_MD, text)
            ]
        }
    }
}

/// Writes a toggled checkbox back to the game settings and updates its
/// [`Checked`] state. The last enabled channel can't be unchecked.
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
    let mut channels = settings.channels;
    channels.set(checkbox.channel, checked);
    if channels.is_empty() {
        return;
    }
    settings.channels = channels;
    if checked {
        commands.entity(change.source).insert(Checked);
    } else {
        commands.entity(change.source).remove::<Checked>();
    }
}

fn on_checked_insert(insert: On<Insert<Checked>>, mut toggles: Toggles) {
    toggles.apply(insert.entity, true);
}

fn on_checked_remove(remove: On<Remove<Checked>>, mut toggles: Toggles) {
    toggles.apply(remove.entity, false);
}

fn toggle_skin(checked: bool) -> theme::Skin {
    if checked {
        theme::TOGGLE_ON
    } else {
        theme::TOGGLE_OFF
    }
}

/// Frame of the check box and fill of its mark.
fn mark_colors(checked: bool) -> (Color, Color) {
    if checked {
        (theme::MINT, theme::MINT)
    } else {
        (theme::VIOLET_DIM, Color::NONE)
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Toggles<'w, 's> {
    toggles: Query<'w, 's, (&'static mut theme::Skin, &'static Children), With<Checkbox>>,
    boxes: Query<'w, 's, (&'static mut BorderColor, &'static Children), Without<Checkbox>>,
    marks: Query<'w, 's, &'static mut BackgroundColor, With<CheckMark>>,
}

impl Toggles<'_, '_> {
    /// Restyles a toggle for its new state; the skin eases the row over.
    fn apply(&mut self, entity: Entity, checked: bool) {
        let Ok((mut skin, children)) = self.toggles.get_mut(entity) else {
            return;
        };
        *skin = toggle_skin(checked);
        let (edge, mark) = mark_colors(checked);
        for child in children.iter() {
            let Ok((mut border, marks)) = self.boxes.get_mut(child) else {
                continue;
            };
            *border = BorderColor::all(edge);
            for mark_entity in marks.iter() {
                if let Ok(mut bg) = self.marks.get_mut(mark_entity) {
                    bg.0 = mark;
                }
            }
        }
    }
}
