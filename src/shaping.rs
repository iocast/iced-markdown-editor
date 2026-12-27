//! Measures text with the text engine Iced draws it with.
//!
//! Letters that join, stacked marks, right-to-left scripts and characters of
//! system fonts get the same positions in the layout as on the screen.

use crate::fonts;
use iced::advanced::graphics::text::{cosmic_text, font_system, to_attributes};
use markdown_editor_core::draw::TextRun;
use markdown_editor_core::fonts::Face;
use markdown_editor_core::{ShapedChar, Shaper};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex, OnceLock};
use unicode_linebreak::linebreaks;
use unicode_segmentation::UnicodeSegmentation;

use cosmic_text::{Attrs, Buffer, Metrics, Shaping, Wrap};

/// Answers kept before the older half is forgotten.
const REMEMBERED: usize = 4096;

/// Remembers answers in two generations: what was not asked for during the
/// last one is forgotten.
#[derive(Debug)]
struct Memory<K, V> {
    recent: HashMap<K, V>,
    older: HashMap<K, V>,
    /// Version of the fonts the answers were found with.
    fonts: Option<u32>,
}

impl<K, V> Default for Memory<K, V> {
    fn default() -> Self {
        Self {
            recent: HashMap::new(),
            older: HashMap::new(),
            fonts: None,
        }
    }
}

impl<K: Hash + Eq, V: Clone> Memory<K, V> {
    fn get(&mut self, key: K, fonts: u32, find: impl FnOnce(&K) -> V) -> V {
        if self.fonts != Some(fonts) {
            self.recent.clear();
            self.older.clear();
            self.fonts = Some(fonts);
        }
        if let Some(value) = self.recent.get(&key) {
            return value.clone();
        }
        let value = self.older.remove(&key).unwrap_or_else(|| find(&key));
        if self.recent.len() >= REMEMBERED / 2 {
            self.older = std::mem::take(&mut self.recent);
        }
        self.recent.insert(key, value.clone());
        value
    }
}

/// Counts the fonts loaded so far. Text is measured again after a change.
pub(crate) fn fonts_version() -> u32 {
    let system = font_system().read().expect("read the font system");
    // `Version` only offers comparison and debug output.
    static SEEN: Mutex<Vec<iced::advanced::graphics::text::Version>> = Mutex::new(Vec::new());
    let mut seen = SEEN.lock().expect("lock the font versions");
    let version = system.version();
    let at = seen.iter().position(|v| *v == version).unwrap_or_else(|| {
        seen.push(version);
        seen.len() - 1
    });
    u32::try_from(at).unwrap_or(u32::MAX)
}

/// Text, face of each character, and the bits of the size.
type Paragraph = (String, Vec<Face>, u32);

/// The [`Shaper`] of the widget.
#[derive(Debug, Default)]
pub(crate) struct IcedShaper {
    memory: Mutex<Memory<Paragraph, Arc<Vec<ShapedChar>>>>,
}

impl Shaper for IcedShaper {
    fn shape(&self, text: &[char], faces: &[Face], size: f32) -> Arc<Vec<ShapedChar>> {
        if text.is_empty() {
            return Arc::default();
        }
        let key = (text.iter().collect(), faces.to_vec(), size.to_bits());
        let fonts = fonts_version();
        let mut memory = self.memory.lock().expect("lock the shaped text");
        memory.get(key, fonts, |(text, faces, _)| {
            Arc::new(shape(text, faces, size))
        })
    }
}

/// Lays out one line of text without breaking it.
fn line<'t>(
    spans: impl Iterator<Item = (&'t str, Attrs<'static>)>,
    size: f32,
    line_height: f32,
) -> Buffer {
    let mut system = font_system().write().expect("write the font system");
    let system = system.raw();
    let mut buffer = Buffer::new_empty(Metrics::new(size, line_height));
    buffer.set_wrap(system, Wrap::None);
    buffer.set_size(system, None, None);
    buffer.set_rich_text(system, spans, &Attrs::new(), Shaping::Advanced, None);
    buffer.shape_until_scroll(system, false);
    buffer
}

fn shape(text: &str, faces: &[Face], size: f32) -> Vec<ShapedChar> {
    let starts: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
    let char_at = |byte: usize| starts.partition_point(|&start| start < byte);

    let mut shaped = vec![
        ShapedChar {
            width: 0.0,
            level: 0,
            break_after: false,
            caret: false,
        };
        starts.len()
    ];
    for (at, _) in text.grapheme_indices(true) {
        shaped[char_at(at)].caret = true;
    }
    for (at, _) in linebreaks(text) {
        shaped[char_at(at) - 1].break_after = true;
    }

    let mut spans = Vec::new();
    let mut from = 0;
    for i in 1..=faces.len() {
        if i == faces.len() || faces[i] != faces[from] {
            let end = starts.get(i).copied().unwrap_or(text.len());
            let attributes = to_attributes(fonts::font(faces[from]));
            spans.push((&text[starts[from]..end], attributes));
            from = i;
        }
    }

    let buffer = line(spans.into_iter(), size, size);
    for glyph in buffer.layout_runs().flat_map(|run| run.glyphs) {
        let (from, to) = (char_at(glyph.start), char_at(glyph.end));
        // A ligature is shared by its letters; a glyph within a letter
        // belongs to that letter.
        let mut letters: Vec<usize> = (from..to).filter(|&i| shaped[i].caret).collect();
        if letters.is_empty() {
            letters.extend((0..=from).rev().find(|&i| shaped[i].caret));
        }
        let share = glyph.w / letters.len().max(1) as f32;
        for i in letters {
            shaped[i].width += share;
        }
        for c in &mut shaped[from..to] {
            c.level = glyph.level.number();
        }
    }
    // Marks go the way of their letter.
    for i in 1..shaped.len() {
        if !shaped[i].caret {
            shaped[i].level = shaped[i - 1].level;
        }
    }
    shaped
}

/// The text of a run as Iced gets it. A run without letters does not tell
/// its direction, so a mark does.
pub(crate) fn content(run: &TextRun) -> String {
    if run.rtl {
        format!("\u{200F}{}", run.content)
    } else {
        run.content.clone()
    }
}

/// Distance from the top of a line to the baseline Iced puts the text on. It
/// depends on the fonts of the characters, so runs of one line would stand
/// at different heights without it.
pub(crate) fn baseline(content: &str, run: &TextRun) -> f32 {
    type Key = (String, Face, u32, u32);
    static MEMORY: OnceLock<Mutex<Memory<Key, f32>>> = OnceLock::new();

    let (size, height) = (run.size, run.line_height);
    let key = (
        content.to_owned(),
        run.face,
        size.to_bits(),
        height.to_bits(),
    );
    let fonts = fonts_version();
    let mut memory = MEMORY
        .get_or_init(Mutex::default)
        .lock()
        .expect("lock the baselines");
    memory.get(key, fonts, |(content, face, ..)| {
        let attributes = to_attributes(fonts::font(*face));
        let buffer = line([(content.as_str(), attributes)].into_iter(), size, height);
        let y = buffer.layout_runs().next().map(|run| run.line_y);
        y.unwrap_or(height)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keyboard::{Key, Modifiers, Named};
    use crate::page::Paper;
    use crate::widget::{EditorState, Inner};
    use markdown_editor_core::doc::Pos;
    use markdown_editor_core::draw::Op;

    const MIXED: &str = "# مرحبا بالعالم\n\n\
        Latin, **مرحبا بالعالم** and שלום **עולם** 123, नमस्ते **दुनिया**, 你好，**世界**.\n\n\
        שלום (**world**) 12.5, `code` و[رابط](https://example.org) نص!\n\n\
        - قائمة **مهمة**\n- cafe\u{301} 👍🏽 office\n\n\
        > اقتباس مع English inside\n\n\
        | A | ب |\n| - | - |\n| नमस्ते | **مرحبا** 你好 |\n";

    fn editor(markdown: &str) -> EditorState {
        let editor = EditorState::with_markdown(markdown).paper(Paper::fill());
        editor.sync(iced::Size::new(420.0, 900.0));
        editor
    }

    #[test]
    fn text_is_drawn_where_it_was_measured() {
        for width in [420.0, 170.0] {
            let editor = editor(MIXED);
            editor.sync(iced::Size::new(width, 900.0));
            let layout = editor.layout.borrow().clone();
            let mut checked = 0;
            for op in editor.content_scene().iter() {
                let Op::Text { run, .. } = op else { continue };
                if run.content == "•" {
                    continue; // drawn by the layout, not a character
                }
                let text = content(run);
                let attributes = to_attributes(fonts::font(run.face));
                let drawn = line([(text.as_str(), attributes)].into_iter(), run.size, 10.0);
                let width: f32 = drawn.layout_runs().map(|run| run.line_w).sum();
                let right = run.origin.x + width;
                let mut edges = layout
                    .lines
                    .iter()
                    .filter(|line| (line.y - run.origin.y).abs() < 0.1)
                    .flat_map(|line| line.boxes.iter().map(|b| b.right))
                    .peekable();
                if edges.peek().is_none() {
                    continue; // a list marker
                }
                let off = edges
                    .map(|x| (x - right).abs())
                    .fold(f32::INFINITY, f32::min);
                assert!(off < 0.6, "{:?} ends {off} px from its place", run.content);
                checked += 1;
            }
            assert!(checked > 20, "{checked}");
        }
    }

    #[test]
    fn a_click_on_each_caret_position_finds_it() {
        let editor = editor(MIXED);
        let layout = editor.layout.borrow().clone();
        for (block, content) in editor.doc.blocks.iter().enumerate() {
            for offset in 0..=content.chars.len() {
                let pos = Pos::new(block, offset);
                let (x, y, height) = layout.caret(pos).expect("a caret position");
                let hit = layout.hit(x, y + height / 2.0);
                let found = layout.caret(hit).expect("a caret position");
                assert_eq!(hit.block, block);
                assert!((found.0 - x).abs() < 0.1, "{pos:?} {hit:?}: {x} {found:?}");
            }
        }
    }

    #[test]
    fn right_to_left_text_runs_to_the_left() {
        let editor = editor("שלום abc\n");
        let layout = editor.layout.borrow();
        let line = &layout.lines[0];
        assert!(line.rtl);
        assert!(line.xs[0] > line.xs[1] && line.xs[1] > line.xs[2]);
        assert!(line.xs[0] > 380.0, "aligned right: {}", line.xs[0]);
        // The Latin word stands left of the Hebrew one and runs to the right.
        assert!(line.boxes[7].left > line.boxes[5].left);
        assert!(line.boxes[7].right < line.boxes[3].left);
    }

    #[test]
    fn letters_join() {
        let width = |text: &str| -> f32 {
            let chars: Vec<char> = text.chars().collect();
            let faces = vec![Face::Sans; chars.len()];
            let shaped = fonts::shared()
                .shaper()
                .unwrap()
                .shape(&chars, &faces, 20.0);
            shaped.iter().map(|c| c.width).sum()
        };
        let apart: f32 = ["م", "ر", "ح", "ب", "ا"].iter().map(|c| width(c)).sum();
        assert!(width("مرحبا") < apart * 0.95);
    }

    #[test]
    fn chinese_breaks_between_characters() {
        let editor = editor(&"你好世界".repeat(30));
        let layout = editor.layout.borrow();
        assert!(layout.lines.len() > 2);
        assert!(layout.lines[0].xs.last().unwrap() - layout.lines[0].xs[0] > 350.0);
    }

    fn press(editor: &mut EditorState, key: Named) {
        editor.focused = true;
        let _ = editor.update(crate::Action(Inner::Key(
            Key::Named(key),
            Modifiers::empty(),
            None,
        )));
    }

    #[test]
    fn arrows_follow_the_screen_and_keep_letters_whole() {
        let mut editor = editor("שלום\n");
        editor.sel.head = Pos::new(0, 1);
        editor.sel.anchor = editor.sel.head;
        press(&mut editor, Named::ArrowLeft);
        assert_eq!(editor.sel.head.offset, 2);
        press(&mut editor, Named::ArrowRight);
        assert_eq!(editor.sel.head.offset, 1);

        let mut editor = self::editor("e\u{301}x\n");
        press(&mut editor, Named::ArrowRight);
        assert_eq!(editor.sel.head.offset, 2);
        press(&mut editor, Named::Backspace);
        assert_eq!(editor.markdown(), "x\n");
    }
}
