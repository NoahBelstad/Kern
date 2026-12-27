#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoMode {
    Select,
    Move,
    Size,
    Rotate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarCategory {
    Home,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapSettings {
    pub move_enabled: bool,
    pub move_step: f32,
    pub scale_enabled: bool,
    pub scale_step: f32,
    pub rotate_enabled: bool,
    pub rotate_deg: f32,
}

impl Default for SnapSettings {
    fn default() -> Self {
        Self {
            move_enabled: true,
            move_step: 0.25,
            scale_enabled: true,
            scale_step: 0.25,
            rotate_enabled: true,
            rotate_deg: 5.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToolbarAction {
    SetGizmoMode(GizmoMode),
    SelectCategory(ToolbarCategory),
    SetSnapSettings(SnapSettings),
}

fn draw_snap_icon(ui: &mut egui::Ui, kind: u8) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    let stroke = egui::Stroke::new(1.25_f32, ui.visuals().text_color());
    let c = rect.center();

    match kind {
        // Move: 4-way cross arrows
        0 => {
            ui.painter().line_segment(
                [egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x, c.y - 5.0), egui::pos2(c.x, c.y + 5.0)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x - 3.0, c.y - 2.0), egui::pos2(c.x - 5.0, c.y)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x - 3.0, c.y + 2.0), egui::pos2(c.x - 5.0, c.y)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x + 3.0, c.y - 2.0), egui::pos2(c.x + 5.0, c.y)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x + 3.0, c.y + 2.0), egui::pos2(c.x + 5.0, c.y)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x - 2.0, c.y - 3.0), egui::pos2(c.x, c.y - 5.0)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x + 2.0, c.y - 3.0), egui::pos2(c.x, c.y - 5.0)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x - 2.0, c.y + 3.0), egui::pos2(c.x, c.y + 5.0)],
                stroke,
            );
            ui.painter().line_segment(
                [egui::pos2(c.x + 2.0, c.y + 3.0), egui::pos2(c.x, c.y + 5.0)],
                stroke,
            );
        }
        // Scale: nested square
        1 => {
            let outer = egui::Rect::from_center_size(c, egui::vec2(10.0, 10.0));
            let inner = egui::Rect::from_center_size(
                egui::pos2(c.x - 1.2, c.y + 1.2),
                egui::vec2(5.0, 5.0),
            );
            ui.painter().rect_stroke(outer, 1.2_f32, stroke);
            ui.painter().rect_stroke(inner, 0.8_f32, stroke);
        }
        // Rotate: circular arc with arrow
        _ => {
            ui.painter().circle_stroke(c, 4.8_f32, stroke);
            ui.painter()
                .circle_filled(c, 1.3_f32, ui.visuals().text_color());
            ui.painter().line_segment(
                [
                    egui::pos2(c.x + 3.0, c.y - 4.0),
                    egui::pos2(c.x + 5.8, c.y - 4.0),
                ],
                stroke,
            );
            ui.painter().line_segment(
                [
                    egui::pos2(c.x + 4.8, c.y - 1.6),
                    egui::pos2(c.x + 5.8, c.y - 4.0),
                ],
                stroke,
            );
        }
    }
}

fn draw_up_down_stepper(
    ui: &mut egui::Ui,
    value: &mut f32,
    step_delta: f32,
    min_val: f32,
    max_val: f32,
) -> bool {
    let mut changed = false;
    let total_size = egui::vec2(12.0, 16.0);
    let (rect, _) = ui.allocate_exact_size(total_size, egui::Sense::hover());

    let top_half = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.center().y));
    let bot_half = egui::Rect::from_min_max(egui::pos2(rect.min.x, rect.center().y), rect.max);

    let up_resp = ui.interact(top_half, ui.id().with("up"), egui::Sense::click());
    let down_resp = ui.interact(bot_half, ui.id().with("down"), egui::Sense::click());

    let up_color = if up_resp.hovered() {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let down_color = if down_resp.hovered() {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().weak_text_color()
    };

    // Up triangle
    let uc = top_half.center();
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(uc.x, uc.y - 2.2_f32),
            egui::pos2(uc.x + 2.8_f32, uc.y + 1.4_f32),
            egui::pos2(uc.x - 2.8_f32, uc.y + 1.4_f32),
        ],
        up_color,
        egui::Stroke::NONE,
    ));

    // Down triangle
    let dc = bot_half.center();
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(dc.x, dc.y + 2.2_f32),
            egui::pos2(dc.x + 2.8_f32, dc.y - 1.4_f32),
            egui::pos2(dc.x - 2.8_f32, dc.y - 1.4_f32),
        ],
        down_color,
        egui::Stroke::NONE,
    ));

    if up_resp.clicked() {
        *value = (*value + step_delta).clamp(min_val, max_val);
        changed = true;
    }
    if down_resp.clicked() {
        *value = (*value - step_delta).clamp(min_val, max_val);
        changed = true;
    }

    changed
}

fn draw_snap_row(
    ui: &mut egui::Ui,
    id_salt: &str,
    enabled: &mut bool,
    value: &mut f32,
    step_delta: f32,
    min_val: f32,
    max_val: f32,
    suffix: &str,
    icon_kind: u8,
) -> bool {
    let mut changed = false;
    ui.push_id(id_salt, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if ui.checkbox(enabled, "").changed() {
                changed = true;
            }

            ui.add_enabled_ui(*enabled, |ui| {
                egui::Frame::none()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .rounding(3.0)
                    .inner_margin(egui::Margin::symmetric(5.0, 0.5_f32))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            draw_snap_icon(ui, icon_kind);

                            let dv = egui::DragValue::new(value)
                                .speed(step_delta * 0.25)
                                .range(min_val..=max_val)
                                .max_decimals(if suffix.is_empty() { 2 } else { 1 })
                                .suffix(suffix)
                                .update_while_editing(false);
                            if ui.add(dv).changed() {
                                changed = true;
                            }

                            changed |=
                                draw_up_down_stepper(ui, value, step_delta, min_val, max_val);
                        });
                    });
            });
        });
    });
    changed
}

pub(crate) fn draw_top_toolbar(
    ctx: &egui::Context,
    active_category: ToolbarCategory,
    active_gizmo: GizmoMode,
    snap: SnapSettings,
    toolbar_action: &mut Option<ToolbarAction>,
) {
    egui::TopBottomPanel::top("top_toolbar_panel")
        .resizable(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                let categories = [(ToolbarCategory::Home, "Home")];
                for (cat, label) in categories {
                    let selected = active_category == cat;
                    if ui.selectable_label(selected, label).clicked() && !selected {
                        *toolbar_action = Some(ToolbarAction::SelectCategory(cat));
                    }
                }
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                match active_category {
                    ToolbarCategory::Home => {
                        let modes = [
                            (GizmoMode::Select, "Select"),
                            (GizmoMode::Move, "Move"),
                            (GizmoMode::Size, "Size"),
                            (GizmoMode::Rotate, "Rotate"),
                        ];

                        for (mode, label) in modes {
                            let is_active = active_gizmo == mode;
                            let btn = egui::Button::new(label)
                                .selected(is_active)
                                .min_size(egui::vec2(58.0, 36.0));

                            if ui.add(btn).clicked() && !is_active {
                                *toolbar_action = Some(ToolbarAction::SetGizmoMode(mode));
                            }
                        }

                        ui.separator();

                        let mut next_snap = snap;
                        let mut changed = false;

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.5_f32;

                            changed |= draw_snap_row(
                                ui,
                                "snap_move",
                                &mut next_snap.move_enabled,
                                &mut next_snap.move_step,
                                0.25,
                                0.01,
                                1000.0,
                                "",
                                0,
                            );
                            changed |= draw_snap_row(
                                ui,
                                "snap_scale",
                                &mut next_snap.scale_enabled,
                                &mut next_snap.scale_step,
                                0.25,
                                0.01,
                                1000.0,
                                "",
                                1,
                            );
                            changed |= draw_snap_row(
                                ui,
                                "snap_rotate",
                                &mut next_snap.rotate_enabled,
                                &mut next_snap.rotate_deg,
                                5.0,
                                0.5,
                                180.0,
                                "°",
                                2,
                            );
                        });

                        if changed {
                            next_snap.move_step = next_snap.move_step.max(0.01);
                            next_snap.scale_step = next_snap.scale_step.max(0.01);
                            next_snap.rotate_deg = next_snap.rotate_deg.clamp(0.5, 180.0);
                            *toolbar_action = Some(ToolbarAction::SetSnapSettings(next_snap));
                        }
                    }
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_home_gizmo_and_stacked_snap_controls_without_action_when_idle() {
        let ctx = egui::Context::default();
        let mut action = None;

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            draw_top_toolbar(
                ctx,
                ToolbarCategory::Home,
                GizmoMode::Select,
                SnapSettings::default(),
                &mut action,
            );
        });

        assert!(action.is_none());
    }
}
