//! Loads system fonts so every supported UI language renders correctly.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

use crate::i18n::Lang;

/// (key, file name in %WINDIR%\Fonts, collection index)
type FontSpec = (&'static str, &'static str, u32);

const SEGOE: FontSpec = ("segoe", "segoeui.ttf", 0);
const YAHEI: FontSpec = ("yahei", "msyh.ttc", 0);
const JHENGHEI: FontSpec = ("jhenghei", "msjh.ttc", 0);
const YUGOTHIC: FontSpec = ("yugothic", "YuGothM.ttc", 0);
const MEIRYO: FontSpec = ("meiryo", "meiryo.ttc", 0);
const MALGUN: FontSpec = ("malgun", "malgun.ttf", 0);
const SIMSUN: FontSpec = ("simsun", "simsun.ttc", 0);

#[derive(Default)]
pub struct FontCache {
    loaded: HashMap<&'static str, Option<Arc<FontData>>>,
}

impl FontCache {
    fn get(&mut self, spec: FontSpec) -> Option<Arc<FontData>> {
        self.loaded
            .entry(spec.0)
            .or_insert_with(|| {
                let dir = std::env::var_os("WINDIR")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| "C:\\Windows".into())
                    .join("Fonts");
                let bytes = std::fs::read(dir.join(spec.1)).ok()?;
                let mut fd = FontData::from_owned(bytes);
                fd.index = spec.2;
                Some(Arc::new(fd))
            })
            .clone()
    }

    /// Applies a font stack whose CJK priority matches `lang`, so Han
    /// characters use the regional glyph shapes the reader expects.
    pub fn apply(&mut self, ctx: &egui::Context, lang: Lang) {
        let cjk_order: Vec<FontSpec> = match lang {
            Lang::Ja => vec![YUGOTHIC, MEIRYO, YAHEI, MALGUN],
            Lang::ZhHant => vec![JHENGHEI, YAHEI, MALGUN],
            Lang::Ko => vec![MALGUN, YAHEI],
            // Simplified Chinese and every non-CJK language: YaHei covers the
            // Han/kana in the language menu, Malgun covers Hangul.
            _ => vec![YAHEI, MALGUN],
        };

        let mut stack: Vec<FontSpec> = vec![SEGOE];
        stack.extend(cjk_order);
        stack.push(SIMSUN); // last-resort Han fallback

        let mut defs = FontDefinitions::default();
        let mut names = Vec::new();
        for spec in stack {
            // SimSun is only needed when no other Han font could be loaded.
            if spec.0 == SIMSUN.0 && names.iter().any(|n| n != SEGOE.0 && n != MALGUN.0) {
                continue;
            }
            // Meiryo is only a substitute for Yu Gothic on older systems.
            if spec.0 == MEIRYO.0 && names.iter().any(|n| n == YUGOTHIC.0) {
                continue;
            }
            if let Some(fd) = self.get(spec) {
                defs.font_data.insert(spec.0.to_owned(), fd);
                names.push(spec.0.to_owned());
            }
        }

        if let Some(prop) = defs.families.get_mut(&FontFamily::Proportional) {
            for (i, n) in names.iter().enumerate() {
                prop.insert(i, n.clone());
            }
        }
        if let Some(mono) = defs.families.get_mut(&FontFamily::Monospace) {
            // Keep the monospace face first; fall back to ours for CJK titles.
            for n in names.iter().filter(|n| n.as_str() != SEGOE.0) {
                mono.push(n.clone());
            }
        }
        ctx.set_fonts(defs);
    }
}
