// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::state::RenderObject;
use eframe::egui;

pub(crate) fn create_layout_job(obj: &RenderObject) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();

    job.halign = match obj.text_align {
        1 => egui::Align::Center,
        2 => egui::Align::Max,
        _ => egui::Align::Min,
    };

    job.wrap.max_width = if obj.text_wrap_width > 0 {
        obj.text_wrap_width as f32
    } else {
        f32::INFINITY
    };
    job.wrap.break_anywhere = false;

    let color =
        egui::Color32::from_rgba_unmultiplied(obj.color.0, obj.color.1, obj.color.2, obj.color.3);
    let font_size = obj.font_size as f32;

    for (text, mode) in &obj.text_segments {
        let mut format = egui::text::TextFormat {
            font_id: egui::FontId::proportional(font_size),
            color,
            ..Default::default()
        };

        match mode {
            1 => {
                format.font_id =
                    egui::FontId::new(font_size, egui::FontFamily::Name("Bold".into()));
            }
            2 => {
                format.italics = true;
            }
            3 => {
                format.font_id =
                    egui::FontId::new(font_size, egui::FontFamily::Name("Bold".into()));
                format.italics = true;
            }
            _ => {}
        }

        job.append(text, 0.0, format);
    }

    job
}

pub(crate) fn measure_or_cache_text(
    obj: &mut RenderObject,
    ctx: Option<&egui::Context>,
) -> (u32, u32) {
    if let Some(ctx) = ctx {
        if obj.galley_dirty || obj.cached_galley.is_none() {
            let job = create_layout_job(obj);
            let galley = ctx.fonts(|f| f.layout_job(job));
            obj.cached_galley = Some(galley);
            obj.galley_dirty = false;
        }
        if let Some(galley) = &obj.cached_galley {
            return (
                galley.rect.width().ceil() as u32,
                galley.rect.height().ceil() as u32,
            );
        }
    }

    let text_len = obj
        .text_segments
        .iter()
        .map(|(s, _)| s.chars().count())
        .sum::<usize>();
    let w = text_len as u32 * (obj.font_size as u32 / 2);
    let h = (obj.font_size as f32 * 1.2) as u32;
    (w, h)
}
