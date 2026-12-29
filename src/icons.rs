use gpui::*;
use std::borrow::Cow;

pub struct Icons;
impl AssetSource for Icons {
    fn load(&self, name: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let path = match name {
            "play" => {
                r#"<path d="M6 4 Q6 2 8 3 L21 11 Q22.5 12 21 13 L8 21 Q6 22 6 20Z" fill="black" stroke="none"/>"#
            }
            "pause" => r#"<path d="M7.5 5V19M16.5 5V19" stroke-width="4.5"/>"#,
            "library" => {
                r#"<path fill="black" stroke="none" d="M1 6a2.5 2.5 0 012.5-2.5H9l2.6 2.7h9A2.4 2.4 0 0123 8.6v.1H1zM1 10h22v8a2.5 2.5 0 01-2.5 2.5h-17A2.5 2.5 0 011 18z"/>"#
            }
            "expanded" => {
                r#"<path d="M2 18V6a2 2 0 012-2h5l3 2h7q2 0 2 2M2 18l3-8h18l-3 10H4z" fill="black" stroke-width="1"/>"#
            }
            "sidebar" => {
                r#"<rect x="2" y="4" width="20" height="16" rx="3"/><path d="M12 4v16m3-12v7h4m-4-5h4"/>"#
            }
            "playing" => r#"<path stroke-width="2.6" d="M4 10v5m5-10v14m6-11v9m5-7v4"/>"#,
            "min" => r#"<path d="M4 12h16"/>"#,
            "max" => r#"<rect x="4" y="4" width="16" height="16" rx="1"/>"#,
            "close" => r#"<path d="M5 5l14 14M5 19L19 5"/>"#,
            "folder" => {
                r#"<path d="M2 7V5Q2 3.5 4 3.5H9L12 6H20Q22 6 22 8V18Q22 20 20 20H4Q2 20 2 18Z M2 9H22"/>"#
            }
            "film" => {
                r#"<path d="M14 2H6Q4 2 4 4V20Q4 22 6 22H18Q20 22 20 20V8ZM14 2V8H20"/><path d="M10 11L15 14L10 17Z" fill="black" stroke-width="1"/>"#
            }
            "next" => r#"<path d="M9 5L16 12L9 19"/>"#,
            "down" => r#"<path d="M5 9L12 16L19 9"/>"#,
            "sound" => {
                r#"<path d="M3 9H7L12 5V19L7 15H3Z M16 9Q18.5 12 16 15 M19 6Q24 12 19 18"/>"#
            }
            "mute" => r#"<path d="M3 9H7L12 5V19L7 15H3Z M16 10L21 15 M16 15L21 10"/>"#,
            _ => return Ok(None),
        };
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none">{path}</svg>"#
        );
        Ok(Some(Cow::Owned(svg.into_bytes())))
    }
    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
pub fn icon(name: &'static str, sz: f32, color: u32) -> Svg {
    svg()
        .path(name)
        .size(px(sz))
        .flex_shrink_0()
        .text_color(rgb(color))
}
