//! Mixed-style text: the shared layout record `paint` draws and `span_at` hit tests, on every
//! platform. The shaping itself lives in `text/rich.rs` (CoreText) and `web/text.rs` (browser).

use crate::geom::{Point, Rect, Size};
use crate::gpu::round_px;
use crate::node::Tree;
use crate::scene::{ClipId, GlyphKey, Scene};
use crate::style::{Curve, Style, TextAlign};
use std::ops::Range;

/// One glyph of a rich paragraph: its font instance, glyph id and pen on the baseline from the
/// layout's top-left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RichGlyph {
    pub font: u32,
    pub glyph: u16,
    pub x: f32,
    pub y: f32,
}

/// One run of one span's glyphs on one line.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub span: u32,
    pub glyphs: Range<u32>,
    /// The run's x extent; y runs from the line's baseline minus ascent to plus descent of the
    /// run's own font.
    pub rect: Rect,
    pub baseline: f32,
    pub line: u32,
}

/// A rich paragraph laid out: its size, its runs and every glyph positioned.
pub(crate) struct RichLayout {
    pub size: Size,
    pub runs: Vec<Run>,
    pub glyphs: Vec<RichGlyph>,
    /// Browser only: the run leases its glyph handles point at.
    #[cfg(target_arch = "wasm32")]
    pub leases: Vec<std::rc::Rc<crate::text::TextLayout>>,
}

fn span_size(sp: &crate::node::SpanStyle, style: &Style) -> f32 {
    let size = sp.size.unwrap_or(style.font_size);
    if size.is_finite() { size.max(0.01) } else { 13.0 }
}

fn visible(rect: Rect, clip: Rect) -> bool {
    let grown = Rect::new(rect.x, rect.y - rect.h, rect.w, rect.h * 3.0);
    !grown.intersect(&clip).is_empty()
}

/// Draws rich node `i` into `content`, its content box in window points. `opacity` is the node's
/// fade; each span's colour or the node's fills its ink.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint(tree: &Tree, i: u32, style: &Style, content: Rect, opacity: f32, scale: f32, clip: ClipId, scene: &mut Scene) {
    let r = tree.rich[i as usize];
    let text = tree.str(r.text);
    if text.is_empty() {
        return;
    }
    let spans = &tree.spans[r.first as usize..(r.first + r.len) as usize];
    let node_font = style.font;
    if !node_font.is_permanent() && !crate::text::font_ready(node_font) {
        return;
    }
    for sp in spans {
        let f = sp.font.unwrap_or(node_font);
        if !f.is_permanent() && !crate::text::font_ready(f) {
            return;
        }
    }
    let laid = crate::text::rich_layout(text, spans, style, Some(content.w), scale);
    let (x, y) = (round_px(content.x * scale) / scale, round_px(content.y * scale) / scale);
    let flush = match style.text_align {
        TextAlign::Center => 0.5,
        TextAlign::End => 1.0,
        _ => 0.0,
    };
    let x = x + flush * (round_px((content.x + content.w) * scale) / scale - x - content.w);
    let clip_rect = scene.clips[clip.0 as usize].rect;

    let mut k = 0;
    while k < laid.runs.len() {
        let run = &laid.runs[k];
        let sp = spans[run.span as usize];
        let Some(bg) = sp.bg else {
            k += 1;
            continue;
        };
        if !bg.paints() {
            k += 1;
            continue;
        }
        let mut rect = run.rect;
        let mut j = k + 1;
        while j < laid.runs.len() {
            let next = &laid.runs[j];
            if next.span != run.span || next.line != run.line || next.rect.x > rect.x + rect.w + 0.01 {
                break;
            }
            let left = rect.x.min(next.rect.x);
            let right = (rect.x + rect.w).max(next.rect.x + next.rect.w);
            let top = rect.y.min(next.rect.y);
            let bottom = (rect.y + rect.h).max(next.rect.y + next.rect.h);
            rect = Rect::new(left, top, right - left, bottom - top);
            j += 1;
        }
        let at = rect.offset(x, y);
        if visible(at, clip_rect) {
            let color = bg.alpha(opacity);
            if color.paints() {
                scene.solid(at, sp.radius, Curve::Continuous, color, clip);
            }
        }
        k = j;
    }

    for run in &laid.runs {
        let sp = spans[run.span as usize];
        if !sp.underline {
            continue;
        }
        let color = sp.color.unwrap_or(style.color).alpha(opacity);
        if !color.paints() {
            continue;
        }
        let at = run.rect.offset(x, y);
        if !visible(at, clip_rect) {
            continue;
        }
        let size = span_size(&sp, style);
        let thickness = (size / 14.0).max(1.0 / scale);
        let underline = Rect::new(at.x, y + run.baseline + size * 0.10, at.w, thickness);
        scene.solid(underline, 0.0, Curve::Circular, color, clip);
    }

    let smoothing = style.font_smoothing;
    for run in &laid.runs {
        if run.glyphs.is_empty() {
            continue;
        }
        let sp = spans[run.span as usize];
        let color = sp.color.unwrap_or(style.color).alpha(opacity);
        if !color.paints() {
            continue;
        }
        let at = run.rect.offset(x, y);
        if !visible(at, clip_rect) {
            continue;
        }
        let ink = scene.ink_color(color);
        let snap = crate::text::pen_snapper(span_size(&sp, style), scale);
        let glyphs = laid.glyphs[run.glyphs.start as usize..run.glyphs.end as usize].iter().map(|g| {
            let origin = snap(Point { x: x + g.x, y: y + g.y });
            (GlyphKey { font: g.font, glyph: g.glyph, subpx: 0, level: 0, smoothing }, origin)
        });
        scene.glyph_packed(ink, clip, glyphs);
    }

    for run in &laid.runs {
        let sp = spans[run.span as usize];
        if !sp.strike {
            continue;
        }
        let color = sp.color.unwrap_or(style.color).alpha(opacity);
        if !color.paints() {
            continue;
        }
        let at = run.rect.offset(x, y);
        if !visible(at, clip_rect) {
            continue;
        }
        let size = span_size(&sp, style);
        let thickness = (size / 14.0).max(1.0 / scale);
        let strike = Rect::new(at.x, y + run.baseline - size * 0.30, at.w, thickness);
        scene.solid(strike, 0.0, Curve::Circular, color, clip);
    }
}

/// Which span of rich node `i` is under `pos`, relative to its content box, at `scale`; `None`
/// beside the text or on trailing spaces.
pub(crate) fn span_at(tree: &Tree, i: u32, style: &Style, content_size: Size, pos: Point, scale: f32) -> Option<usize> {
    let r = tree.rich[i as usize];
    let text = tree.str(r.text);
    if text.is_empty() {
        return None;
    }
    let spans = &tree.spans[r.first as usize..(r.first + r.len) as usize];
    let laid = crate::text::rich_layout(text, spans, style, Some(content_size.w), scale);
    laid.runs.iter().rev().find(|run| run.rect.contains(pos)).map(|run| run.span as usize)
}

/// Whether rich node `i` has a span that asks for a cursor.
pub(crate) fn has_cursor(tree: &Tree, i: u32) -> bool {
    let r = tree.rich[i as usize];
    tree.spans[r.first as usize..(r.first + r.len) as usize].iter().any(|s| s.cursor.is_some())
}
