//! iOS system clipboard integration through UIKit's UIPasteboard.
//!
//! egui-winit may suppress paste events while its private clipboard string is
//! empty. Seed it once, then replace that marker with the real system text.
//! UIKit reads happen only in response to a paste event, respecting iOS's
//! paste privacy prompt; egui's CopyText output is mirrored after each frame.

use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};

const SEED: &str = "\u{200b}rustudio-clipboard-seed\u{200b}";
static SEEDED: AtomicBool = AtomicBool::new(false);

unsafe extern "C" {
    fn rustudio_ios_clipboard_get(buffer: *mut std::ffi::c_char, capacity: usize) -> isize;
    fn rustudio_ios_clipboard_set(value: *const std::ffi::c_char);
}

fn get() -> Option<String> {
    let needed = unsafe { rustudio_ios_clipboard_get(std::ptr::null_mut(), 0) };
    if needed <= 0 {
        return None;
    }
    let mut bytes = vec![0u8; needed as usize + 1];
    let written = unsafe { rustudio_ios_clipboard_get(bytes.as_mut_ptr().cast(), bytes.len()) };
    if written <= 0 || written as usize > needed as usize {
        return None;
    }
    String::from_utf8(bytes[..written as usize].to_vec()).ok()
}

fn set(text: &str) {
    let Ok(text) = CString::new(text) else { return };
    unsafe { rustudio_ios_clipboard_set(text.as_ptr()) };
}

/// Replace egui-winit's paste marker with the current iOS system clipboard.
pub fn before_frame(raw: &mut egui::RawInput) {
    if !raw.events.iter().any(|event| matches!(event, egui::Event::Paste(_))) {
        return;
    }
    let system = get();
    raw.events.retain_mut(|event| {
        let egui::Event::Paste(text) = event else { return true };
        match &system {
            Some(value) => {
                *text = value.clone();
                true
            }
            None => text.as_str() != SEED,
        }
    });
}

/// Seed egui-winit once, then mirror real text copied by egui into UIKit.
pub fn after_frame(ctx: &egui::Context) {
    if !SEEDED.swap(true, Ordering::SeqCst) {
        ctx.copy_text(SEED.to_string());
        return;
    }
    let copied = ctx.output(|output| {
        output.commands.iter().rev().find_map(|command| match command {
            egui::OutputCommand::CopyText(text) if !text.is_empty() && text != SEED => Some(text.clone()),
            _ => None,
        })
    });
    if let Some(text) = copied {
        set(&text);
    }
}
