//! UIKit safe-area integration for the iOS editor.
use egui::epaint::MarginF32;

unsafe extern "C" {
    fn rustudio_ios_get_safe_area_insets(
        top: *mut f32,
        left: *mut f32,
        bottom: *mut f32,
        right: *mut f32,
    );
}

/// Refresh the UIKit insets each frame so rotation and window changes are followed.
pub fn before_frame(raw: &mut egui::RawInput) {
    let (mut top, mut left, mut bottom, mut right) = (0.0, 0.0, 0.0, 0.0);
    unsafe {
        rustudio_ios_get_safe_area_insets(&mut top, &mut left, &mut bottom, &mut right);
    }
    raw.safe_area_insets = Some(egui::SafeAreaInsets(MarginF32 {
        top,
        left,
        bottom,
        right,
    }));
}

/// Constrain the editor UI to the safe content rectangle, leaving the status
/// bar, camera cutout and home-indicator regions clear.
pub fn child(ui: &mut egui::Ui) -> egui::Ui {
    let full = ui.available_rect_before_wrap();
    let rect = full.intersect(ui.ctx().content_rect());
    if rect != full {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        let strips = [
            egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, rect.min.y)),
            egui::Rect::from_min_max(egui::pos2(full.min.x, rect.max.y), full.max),
            egui::Rect::from_min_max(full.min, egui::pos2(rect.min.x, full.max.y)),
            egui::Rect::from_min_max(egui::pos2(rect.max.x, full.min.y), full.max),
        ];
        for strip in strips {
            if strip.is_positive() {
                painter.rect_filled(strip, 0.0, rustudio_engine::theme::BG);
            }
        }
    }
    ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("ios-safe-area"))
}
