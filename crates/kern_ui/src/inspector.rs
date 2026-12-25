#[derive(Debug, Clone, PartialEq)]
pub enum InspectorKindData {
    Folder,
    Part {
        size: [f32; 3],
        position: [f32; 3],
        rotation_deg: [f32; 3],
        use_texture: bool,
        texture_path: String,
        use_color: bool,
        color: [f32; 3],
    },
    Light {
        position: [f32; 3],
        color: [f32; 3],
        intensity: f32,
        shadows_enabled: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct InspectorSelection {
    pub id: usize,
    pub name: String,
    pub kind: InspectorKindData,
    pub is_workspace: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InspectorEdit {
    Rename {
        id: usize,
        name: String,
    },
    PartTransform {
        id: usize,
        size: [f32; 3],
        position: [f32; 3],
        rotation_deg: [f32; 3],
    },
    PartAppearance {
        id: usize,
        use_texture: bool,
        texture_path: String,
        use_color: bool,
        color: [f32; 3],
    },
    LightProps {
        id: usize,
        position: [f32; 3],
        color: [f32; 3],
        intensity: f32,
        shadows_enabled: bool,
    },
}

fn draw_vec3_row(ui: &mut egui::Ui, label: &str, values: &mut [f32; 3], speed: f32) -> bool {
    let mut changed = false;
    ui.label(label);
    ui.horizontal(|ui| {
        for (axis, v) in ["X", "Y", "Z"].iter().zip(values.iter_mut()) {
            ui.label(*axis);
            let resp = ui.add(
                egui::DragValue::new(v)
                    .speed(speed)
                    .max_decimals(2),
            );
            if resp.changed() {
                changed = true;
            }
        }
    });
    changed
}

pub(crate) fn draw_inspector_panel(
    ctx: &egui::Context,
    selection: Option<&InspectorSelection>,
    inspector_edit: &mut Option<InspectorEdit>,
) {
    egui::SidePanel::left("inspector_panel")
        .default_width(260.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("Inspector");
            ui.separator();

            let Some(sel) = selection else {
                ui.label("No object selected.");
                return;
            };

            let class_name = match sel.kind {
                InspectorKindData::Folder => "Folder",
                InspectorKindData::Part { .. } => "Part",
                InspectorKindData::Light { .. } => "Light",
            };
            ui.label(format!("Class: {class_name}"));
            ui.separator();

            let mut name = sel.name.clone();
            ui.label("Name");
            if sel.is_workspace {
                ui.add_enabled(false, egui::TextEdit::singleline(&mut name));
            } else if ui.text_edit_singleline(&mut name).changed() {
                *inspector_edit = Some(InspectorEdit::Rename {
                    id: sel.id,
                    name,
                });
            }

            match &sel.kind {
                InspectorKindData::Folder => {
                    if sel.is_workspace {
                        ui.add_space(6.0);
                        ui.label("Workspace is permanent and cannot be renamed or deleted.");
                    }
                }
                InspectorKindData::Part {
                    size,
                    position,
                    rotation_deg,
                    use_texture,
                    texture_path,
                    use_color,
                    color,
                } => {
                    let mut next_size = *size;
                    let mut next_pos = *position;
                    let mut next_rot = *rotation_deg;

                    ui.add_space(6.0);
                    let size_changed = draw_vec3_row(ui, "Size", &mut next_size, 0.1);
                    let pos_changed = draw_vec3_row(ui, "Position", &mut next_pos, 0.1);
                    let rot_changed = draw_vec3_row(ui, "Rotation (deg)", &mut next_rot, 1.0);

                    if size_changed || pos_changed || rot_changed {
                        next_size[0] = next_size[0].max(0.01);
                        next_size[1] = next_size[1].max(0.01);
                        next_size[2] = next_size[2].max(0.01);
                        *inspector_edit = Some(InspectorEdit::PartTransform {
                            id: sel.id,
                            size: next_size,
                            position: next_pos,
                            rotation_deg: next_rot,
                        });
                    }

                    ui.separator();
                    ui.label("Appearance");

                    let mut next_use_tex = *use_texture;
                    let mut next_tex_path = texture_path.clone();
                    let mut next_use_col = *use_color;
                    let mut next_col = *color;

                    let tex_toggle = ui.checkbox(&mut next_use_tex, "Use Texture").changed();

                    let mut path_changed = false;
                    ui.add_enabled_ui(next_use_tex, |ui| {
                        ui.label("Texture Image (empty = default crate)");
                        ui.horizontal(|ui| {
                            path_changed = ui
                                .add(
                                    egui::TextEdit::singleline(&mut next_tex_path)
                                        .hint_text("Path or drop image..."),
                                )
                                .changed();
                            if !next_tex_path.is_empty() && ui.button("Clear").clicked() {
                                next_tex_path.clear();
                                path_changed = true;
                            }
                        });

                        let dropped_files = ui.input(|i| i.raw.dropped_files.clone());
                        if let Some(file) = dropped_files.into_iter().next() {
                            if let Some(path) = file.path {
                                next_tex_path = path.display().to_string();
                                path_changed = true;
                            }
                        }

                        let hovering_files = ui.input(|i| !i.raw.hovered_files.is_empty());
                        if hovering_files {
                            ui.colored_label(
                                egui::Color32::LIGHT_BLUE,
                                "Drop image file to set texture path",
                            );
                        }
                    });

                    let col_toggle = ui.checkbox(&mut next_use_col, "Use Color").changed();

                    let mut picker_changed = false;
                    ui.horizontal(|ui| {
                        ui.label("Color");
                        ui.add_enabled_ui(next_use_col, |ui| {
                            picker_changed = ui.color_edit_button_rgb(&mut next_col).changed();
                        });
                    });

                    if tex_toggle || path_changed || col_toggle || picker_changed {
                        *inspector_edit = Some(InspectorEdit::PartAppearance {
                            id: sel.id,
                            use_texture: next_use_tex,
                            texture_path: next_tex_path,
                            use_color: next_use_col,
                            color: next_col,
                        });
                    }
                }
                InspectorKindData::Light {
                    position,
                    color,
                    intensity,
                    shadows_enabled,
                } => {
                    let mut next_pos = *position;
                    let mut next_color = *color;
                    let mut next_intensity = *intensity;
                    let mut next_shadows = *shadows_enabled;

                    ui.add_space(6.0);
                    let pos_changed = draw_vec3_row(ui, "Position", &mut next_pos, 0.25);
                    let col_changed = draw_vec3_row(ui, "Color (RGB)", &mut next_color, 0.02);

                    ui.label("Intensity");
                    let int_changed = ui
                        .add(
                            egui::DragValue::new(&mut next_intensity)
                                .speed(0.1)
                                .range(0.0..=100.0)
                                .max_decimals(2),
                        )
                        .changed();

                    let shd_changed = ui
                        .checkbox(&mut next_shadows, "Shadows Enabled")
                        .changed();

                    if pos_changed || col_changed || int_changed || shd_changed {
                        next_color[0] = next_color[0].clamp(0.0, 1.0);
                        next_color[1] = next_color[1].clamp(0.0, 1.0);
                        next_color[2] = next_color[2].clamp(0.0, 1.0);
                        next_intensity = next_intensity.max(0.0);
                        *inspector_edit = Some(InspectorEdit::LightProps {
                            id: sel.id,
                            position: next_pos,
                            color: next_color,
                            intensity: next_intensity,
                            shadows_enabled: next_shadows,
                        });
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_none_part_and_light_selections_cleanly() {
        let ctx = egui::Context::default();
        let mut edit = None;

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            draw_inspector_panel(ctx, None, &mut edit);
        });
        assert!(edit.is_none());

        let part_sel = InspectorSelection {
            id: 2,
            name: "Part".to_string(),
            kind: InspectorKindData::Part {
                size: [4.0, 1.0, 2.0],
                position: [0.0, 0.5, 0.0],
                rotation_deg: [0.0, 0.0, 0.0],
                use_texture: false,
                texture_path: String::new(),
                use_color: true,
                color: [1.0, 0.0, 0.0],
            },
            is_workspace: false,
        };
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            draw_inspector_panel(ctx, Some(&part_sel), &mut edit);
        });
        assert!(edit.is_none());

        let light_sel = InspectorSelection {
            id: 1,
            name: "Light".to_string(),
            kind: InspectorKindData::Light {
                position: [10.0, 25.0, 12.0],
                color: [1.0, 1.0, 1.0],
                intensity: 4.0,
                shadows_enabled: true,
            },
            is_workspace: false,
        };
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            draw_inspector_panel(ctx, Some(&light_sel), &mut edit);
        });
        assert!(edit.is_none());
    }
}
