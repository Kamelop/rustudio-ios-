//! UIKit safe-area integration for the iOS editor.
use egui::epaint::MarginF32;

unsafe extern "C" {
    fn rustudio_ios_get_content_view_origin(x: *mut f32, y: *mut f32);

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

    // winit 0.30 reports iOS touch positions in UIWindow coordinates
    // (UITouch::locationInView(nil)). egui's surface coordinates are local
    // to the WinitView. They normally share an origin, but can diverge when
    // the UIWindow is adopted into a UIScene or after orientation/layout
    // changes. Convert every positional input event to the content view's
    // coordinate space before either egui or the editor touch layer reads it.
    let (mut origin_x, mut origin_y) = (0.0, 0.0);
    unsafe {
        rustudio_ios_get_content_view_origin(&mut origin_x, &mut origin_y);
    }
    if origin_x != 0.0 || origin_y != 0.0 {
        let offset = egui::vec2(origin_x, origin_y);
        for event in &mut raw.events {
            match event {
                egui::Event::Touch { pos, .. }
                | egui::Event::PointerMoved(pos)
                | egui::Event::PointerButton { pos, .. } => *pos -= offset,
                _ => {}
            }
        }
    }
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
