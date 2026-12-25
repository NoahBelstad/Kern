#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExplorerKind {
    Folder,
    Part,
    Light,
}

#[derive(Debug, Clone)]
pub struct ExplorerItem {
    pub id: usize,
    pub name: String,
    pub kind: ExplorerKind,
    pub depth: usize,
    pub selected: bool,
    pub is_workspace: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExplorerAction {
    Select(usize),
    AddFolder { parent_id: usize },
    AddPart { parent_id: usize },
    AddLight { parent_id: usize },
    Delete(usize),
}

pub(crate) fn draw_explorer_panel(
    ctx: &egui::Context,
    explorer_items: &[ExplorerItem],
    explorer_action: &mut Option<ExplorerAction>,
) {
    egui::SidePanel::right("explorer_panel")
        .default_width(240.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("Explorer");
            ui.separator();

            for item in explorer_items {
                let kind_tag = match item.kind {
                    ExplorerKind::Folder => "[Folder]",
                    ExplorerKind::Part => "[Part]",
                    ExplorerKind::Light => "[Light]",
                };
                let label = format!("{kind_tag} {}", item.name);

                let response = ui
                    .horizontal(|ui| {
                        if item.depth > 0 {
                            ui.add_space((item.depth as f32) * 16.0);
                        }
                        ui.selectable_label(item.selected, label)
                    })
                    .inner;

                if response.clicked() {
                    *explorer_action = Some(ExplorerAction::Select(item.id));
                }

                response.context_menu(|ui| {
                    ui.menu_button("Add Child", |ui| {
                        if ui.button("Folder").clicked() {
                            *explorer_action = Some(ExplorerAction::AddFolder {
                                parent_id: item.id,
                            });
                            ui.close_menu();
                        }
                        if ui.button("Part").clicked() {
                            *explorer_action = Some(ExplorerAction::AddPart {
                                parent_id: item.id,
                            });
                            ui.close_menu();
                        }
                        if ui.button("Light").clicked() {
                            *explorer_action = Some(ExplorerAction::AddLight {
                                parent_id: item.id,
                            });
                            ui.close_menu();
                        }
                    });

                    if !item.is_workspace {
                        ui.separator();
                        if ui.button("Delete").clicked() {
                            *explorer_action = Some(ExplorerAction::Delete(item.id));
                            ui.close_menu();
                        }
                    }
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_empty_and_populated_explorer_without_action() {
        let ctx = egui::Context::default();
        let mut action = None;

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            draw_explorer_panel(ctx, &[], &mut action);
        });
        assert!(action.is_none());

        let items = vec![
            ExplorerItem {
                id: 0,
                name: "Workspace".to_string(),
                kind: ExplorerKind::Folder,
                depth: 0,
                selected: true,
                is_workspace: true,
            },
            ExplorerItem {
                id: 1,
                name: "SpawnPad".to_string(),
                kind: ExplorerKind::Part,
                depth: 1,
                selected: false,
                is_workspace: false,
            },
        ];

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            draw_explorer_panel(ctx, &items, &mut action);
        });
        assert!(action.is_none());
    }
}
