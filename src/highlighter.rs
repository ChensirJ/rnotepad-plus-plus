use eframe::egui::{
    text::{LayoutJob, TextFormat},
    Color32, FontId,
};
const KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "pub", "struct", "impl", "use", "mod", "if", "else", "for", "while",
    "return", "class", "function", "const", "import", "from",
];
pub fn layout(text: &str, font_size: f32, dark: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    let normal = if dark {
        Color32::LIGHT_GRAY
    } else {
        Color32::DARK_GRAY
    };
    let font = FontId::monospace(font_size);
    for (line_no, line) in text.split_inclusive('\n').enumerate() {
        if line_no > 0 {
            job.append(
                "\n",
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: normal,
                    ..Default::default()
                },
            );
        }
        let mut start = 0;
        for (i, word) in line.char_indices() {
            if !(word.is_ascii_alphanumeric() || word == '_') {
                continue;
            }
            let end = i + word.len_utf8();
            if start < i {
                job.append(
                    &line[start..i],
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: normal,
                        ..Default::default()
                    },
                );
            }
            let color = if KEYWORDS.contains(&&line[i..end]) {
                Color32::from_rgb(130, 180, 255)
            } else if line[i..end].chars().all(|c| c.is_ascii_digit()) {
                Color32::from_rgb(220, 180, 120)
            } else {
                normal
            };
            job.append(
                &line[i..end],
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color,
                    ..Default::default()
                },
            );
            start = end;
        }
        if start < line.len() {
            job.append(
                &line[start..],
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: normal,
                    ..Default::default()
                },
            );
        }
    }
    job
}
