//! In-game inspector (enabled with the `debug` feature, e.g. `just dev`).

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use crate::{game::session::Session, nback::Channel, settings::GameSettings, state::AppState};

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(bevy_egui::EguiPlugin::default())
            .add_systems(EguiPrimaryContextPass, debug_ui_system);
    }
}

fn row(ui: &mut egui::Ui, label: &str, value: impl Into<egui::WidgetText>) {
    ui.label(label);
    ui.label(value);
    ui.end_row();
}

fn flag(on: bool) -> &'static str {
    if on { "🟢" } else { "⚫" }
}

fn section(ui: &mut egui::Ui, title: &str, add_rows: impl FnOnce(&mut egui::Ui)) {
    ui.separator();
    egui::CollapsingHeader::new(title)
        .default_open(true)
        .show(ui, |ui| egui::Grid::new(title).show(ui, add_rows));
}

fn debug_ui_system(
    mut contexts: EguiContexts,
    app_state: Res<State<AppState>>,
    settings: Res<GameSettings>,
    session: Option<Single<&Session>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    egui::Window::new("🐛 Debug")
        .resizable(true)
        .vscroll(true)
        .show(ctx, |ui| {
            ui.label(format!("App State: {:?}", app_state.get()));

            section(ui, "Settings", |ui| {
                row(ui, "N-back level", settings.n.to_string());
                row(ui, "Rounds", settings.rounds().to_string());
                row(ui, "Round time", format!("{:.1}s", settings.round_time));
                for channel in Channel::ALL {
                    row(
                        ui,
                        channel.label(),
                        flag(settings.channels.contains(channel)),
                    );
                }
            });

            let Some(session) = session else {
                return;
            };
            let game = &session.game;
            let timer = &session.timer;

            section(ui, "Game", |ui| {
                row(ui, "N-back", game.n().to_string());
                row(
                    ui,
                    "Round",
                    format!("{} / {}", game.round() + 1, game.total_rounds()),
                );
                ui.label("Timer");
                ui.add(
                    egui::ProgressBar::new(timer.fraction())
                        .text(format!("{:.1}s", timer.remaining_secs())),
                );
                ui.end_row();
            });

            section(ui, "Channels (match / answered)", |ui| {
                for channel in game.channels().iter() {
                    let is_match = game.is_match(game.round(), channel);
                    let answered = game.answers().contains(channel);
                    row(
                        ui,
                        channel.label(),
                        format!("{} {}", flag(is_match), flag(answered)),
                    );
                }
            });

            let total = game.score().total(game.channels());
            section(ui, "Score", |ui| {
                row(ui, "Correct", total.correct().to_string());
                row(ui, "Wrong", total.wrong().to_string());
                row(ui, "F1 Score", format!("{}%", total.f1_percent()));
            });
        });
}
