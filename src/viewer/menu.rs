use eframe::egui::{global_theme_preference_buttons, Button, MenuBar, Ui};

use super::{actions::Action, ViewerApp};

impl ViewerApp {
    pub(super) fn ui_menu_bar(&mut self, ui: &mut Ui) {
        MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui
                    .add(
                        Button::new("Open")
                            .shortcut_text(ui.ctx().format_shortcut(&self.shortcut.file_open)),
                    )
                    .clicked()
                {
                    self.actions.push_back(Action::FileOpen);
                }

                ui.menu_button("Open Recent", |ui| {
                    let recent_files = self.storage.recent_files.iter();

                    let is_empty = recent_files.len() == 0;

                    for file in recent_files {
                        let file_name = file
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();

                        if ui
                            .button(file_name)
                            .on_hover_text(file.to_string_lossy().to_string())
                            .clicked()
                        {
                            self.actions
                                .push_back(Action::FileOpenPath(file.to_path_buf()));
                        }
                    }

                    if !is_empty {
                        ui.separator();
                    }

                    if is_empty {
                        ui.label("No recently opened files.");
                    } else {
                        if ui.button("Clean Recent").clicked() {
                            self.actions.push_back(Action::RecentFilesClean);
                        }
                    }
                });

                ui.separator();

                if self.has_editor_installed {
                    if ui.button("Open in Editor").clicked() {
                        self.actions.push_back(Action::OpenEditor);
                    }

                    ui.separator();
                }

                if ui.button("Export").clicked() {
                    self.actions.push_back(Action::Export);
                }

                ui.separator();

                if ui
                    .add(
                        Button::new("Close")
                            .shortcut_text(ui.ctx().format_shortcut(&self.shortcut.file_close)),
                    )
                    .clicked()
                {
                    self.actions.push_back(Action::PpdChanged(Box::new(None)));
                }

                if ui
                    .add(
                        Button::new("Quit")
                            .shortcut_text(ui.ctx().format_shortcut(&self.shortcut.app_quit)),
                    )
                    .clicked()
                {
                    self.actions.push_back(Action::AppQuit);
                }
            });

            ui.menu_button("View", |ui| {
                if ui
                    .add(
                        Button::new("Zoom Out")
                            .shortcut_text(ui.ctx().format_shortcut(&self.shortcut.zoom_out)),
                    )
                    .clicked()
                {
                    self.actions
                        .push_back(Action::ViewportZoomTo(self.viewport.scale * 0.5));
                }

                if ui
                    .add(
                        Button::new("Zoom In")
                            .shortcut_text(ui.ctx().format_shortcut(&self.shortcut.zoom_in)),
                    )
                    .clicked()
                {
                    self.actions
                        .push_back(Action::ViewportZoomTo(self.viewport.scale * 2.0));
                }

                if ui
                    .add(
                        Button::new("Zoom 1:1")
                            .shortcut_text(ui.ctx().format_shortcut(&self.shortcut.zoom_reset)),
                    )
                    .clicked()
                {
                    self.actions.push_back(Action::ViewportZoomReset);
                }

                ui.separator();

                if ui
                    .add(
                        Button::new("Center In Viewport").shortcut_text(
                            ui.ctx().format_shortcut(&self.shortcut.viewport_center),
                        ),
                    )
                    .clicked()
                {
                    self.actions.push_back(Action::ViewportCenter);
                }

                if ui
                    .add(
                        Button::new("Fit In Viewport")
                            .shortcut_text(ui.ctx().format_shortcut(&self.shortcut.viewport_fit)),
                    )
                    .clicked()
                {
                    self.actions.push_back(Action::ViewportFit);
                }

                global_theme_preference_buttons(ui);
            });

            ui.menu_button("Help", |ui| {
                if ui.button("About").clicked() {
                    self.actions.push_back(Action::WindowAboutVisible(true));
                }
            });
        });
    }
}
