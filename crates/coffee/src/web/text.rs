//! The browser shapes, measures and rasterizes whole lines. Coffee owns wrapping, alignment,
//! editing geometry and the lifetime of the run handles in the scene. Measurement never allocates
//! atlas space: only painting a visible layout calls `run`.

use crate::geom::{Point, Rect, Size};
use crate::node::SpanStyle;
use crate::rich::{RichGlyph, RichLayout, Run};
use crate::style::{Font, Style, TextAlign};
use crate::sys::web;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

const SYSTEM: &str = "system-ui, -apple-system, sans-serif";
const MONO: &str = "ui-monospace, 'SFMono-Regular', Menlo, Consolas, monospace";
const FIRST_CUSTOM: u32 = Font::TABULAR_SLASHED.0 + 1;
const EPS: f32 = 0.01;
const BUDGET: usize = 2048;
const MAX_CACHED_BYTES: usize = 1024;

thread_local! {
    static FONTS: RefCell<Fonts> = RefCell::default();
    static CACHE: RefCell<Cache> = RefCell::default();
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    static QUARTERS: Cell<bool> = const { Cell::new(false) };
    static FULL_LINES: Cell<bool> = const { Cell::new(false) };
    static WAITING: Cell<bool> = const { Cell::new(false) };
    static RICH: RefCell<RichCache> = RefCell::default();
}

#[derive(Default)]
struct Fonts {
    by_name: HashMap<Box<str>, Font>,
    families: Vec<String>,
}

fn quoted(name: &str) -> String {
    let mut out = String::from("\"");
    for c in name.chars() {
        if matches!(c, '"' | '\\') {
            out.push('\\');
        }
        out.push(if c.is_control() { ' ' } else { c });
    }
    out.push('"');
    out
}

impl Fonts {
    fn intern(&mut self, name: &str) -> Font {
        if name.is_empty() {
            return Font::SYSTEM;
        }
        if let Some(&font) = self.by_name.get(name) {
            return font;
        }
        let font = Font(FIRST_CUSTOM + self.families.len() as u32);
        self.families.push(format!("{}, {SYSTEM}", quoted(name)));
        self.by_name.insert(name.into(), font);
        font
    }

    fn family(&self, font: Font) -> &str {
        match font {
            Font::SYSTEM => SYSTEM,
            Font::MONO | Font::TABULAR | Font::TABULAR_SLASHED => MONO,
            _ => self
                .families
                .get(font.0.wrapping_sub(FIRST_CUSTOM) as usize)
                .map_or(SYSTEM, String::as_str),
        }
    }
}

impl Font {
    /// An installed or page-provided CSS font family, falling back to the system UI font.
    pub fn family(name: &str) -> Font {
        FONTS.with_borrow_mut(|fonts| fonts.intern(name))
    }

    /// A face exposed to the page under its PostScript name.
    pub fn postscript(name: &str) -> Font {
        Self::family(name)
    }

    /// A page-provided `@font-face` named by its file path (append `#index` for collection faces after the first).
    pub fn file(path: &str, index: u32) -> Font {
        if index == 0 {
            Self::family(path)
        } else {
            Self::family(&format!("{path}#{index}"))
        }
    }

    /// Uses fixed-width digits; named families keep the numeric features of their CSS face.
    pub fn tabular(self) -> Font {
        if self == Font::SYSTEM {
            Font::TABULAR
        } else {
            self
        }
    }

    pub(crate) fn is_permanent(self) -> bool {
        matches!(self, Font::SYSTEM | Font::MONO | Font::TABULAR | Font::TABULAR_SLASHED)
    }
}

/// Browser fallback fonts draw immediately; a named face may still change when web fonts land.
pub(crate) fn font_ready(font: Font) -> bool {
    if font.0 < FIRST_CUSTOM {
        return true;
    }
    WAITING.set(true);
    FONTS.with_borrow(|fonts| ((font.0 - FIRST_CUSTOM) as usize) < fonts.families.len())
}

pub(crate) fn take_waiting() -> bool {
    WAITING.replace(false)
}

fn finite(v: f32, default: f32) -> f32 {
    if v.is_finite() { v } else { default }
}

fn dpr(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// The font used by measurement, atlas drawing and the DOM text editor.
pub(crate) fn css_font(style: &Style) -> String {
    let italic = if style.italic { "italic " } else { "" };
    let weight = finite(style.weight, 400.0).round().clamp(1.0, 1000.0);
    let size = finite(style.font_size, 13.0).max(0.01);
    FONTS.with_borrow(|fonts| format!("{italic}{weight} {size}px {}", fonts.family(style.font)))
}

/// Include trailing whitespace in line alignment, and shape at the next larger size than the one
/// asked for.
pub fn full_line_layout() {
    if !FULL_LINES.replace(true) {
        invalidate();
    }
}

/// Allow horizontal run origins on quarter device pixels instead of whole pixels.
pub fn quarter_pixel_pens() {
    QUARTERS.set(true);
}

/// A complete run is one atlas rectangle: keep its texels on device pixels by default.
pub(crate) fn snap_origin(origin: Point, _size: f32, scale: f32) -> Point {
    let scale = dpr(scale);
    let x_scale = if QUARTERS.get() { scale * 4.0 } else { scale };
    Point {
        x: crate::gpu::round_px(origin.x * x_scale) / x_scale,
        y: crate::gpu::round_px(origin.y * scale) / scale,
    }
}

pub(crate) fn set_scale(scale: f32) {
    let scale = dpr(scale);
    if SCALE.replace(scale) != scale {
        invalidate();
    }
}

pub(crate) fn build_scale() -> f32 {
    SCALE.get()
}

/// The unrounded advance of the widest line, excluding trailing whitespace.
pub fn text_advance(s: &str, size: f32, weight: u16, font: Font) -> f32 {
    let style = Style {
        font,
        font_size: size,
        weight: weight as f32,
        ..Style::default()
    };
    cached(s, &style, None, build_scale(), |_, block| block.width)
}

/// How wide a text node with this size, weight and font measures on one line.
pub fn text_width(s: &str, size: f32, weight: u16, font: Font) -> f32 {
    let style = Style {
        font,
        font_size: size,
        weight: weight as f32,
        ..Style::default()
    };
    measure(s, &style, None, build_scale()).w
}

/// The size a text node takes when wrapped at `max_w` points.
pub fn text_size(s: &str, size: f32, max_w: f32, font: Font) -> Size {
    let style = Style {
        font,
        font_size: size,
        ..Style::default()
    };
    measure(s, &style, Some(max_w), build_scale())
}

pub(crate) struct PositionedGlyph {
    pub font: u32,
    pub glyph: u16,
    pub x: f32,
    pub y: f32,
    _lease: Rc<u32>,
}

pub(crate) struct TextLayout {
    pub size: Size,
    pub glyphs: Vec<PositionedGlyph>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct FaceKey {
    font: Font,
    size: u32,
    weight: u32,
    italic: bool,
    tracking: u32,
    scale: u32,
}

impl FaceKey {
    fn new(s: &Style, scale: f32) -> Self {
        Self {
            font: s.font,
            size: s.font_size.to_bits(),
            weight: s.weight.to_bits(),
            italic: s.italic,
            tracking: s.tracking.to_bits(),
            scale: scale.to_bits(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Params {
    width: u32,
    height: u32,
    lines: u16,
    align: u8,
}

struct Advance {
    width: f32,
    used: u64,
}

struct Metrics {
    frame: u64,
    css: String,
    shaping_css: Option<String>,
    tracking: f32,
    scale: f32,
    size: f32,
    ascent: f32,
    descent: f32,
    height: f32,
    widths: HashMap<Box<str>, Advance>,
    runs: HashMap<Box<str>, Rc<u32>>,
}

impl Metrics {
    fn new(style: &Style, scale: f32) -> Self {
        let size = finite(style.font_size, 13.0).max(0.01);
        let css = css_font(style);
        let shaping_css = FULL_LINES.get().then(|| {
            css_font(&Style {
                font_size: size.next_up(),
                ..*style
            })
        });
        let tracking = finite(style.tracking, 0.0);
        let mut m = [0.0; 4];
        web::measure("Mg", &css, tracking, &mut m);
        let ascent = finite(m[1], size * 0.8).max(0.0);
        let descent = finite(m[2], size * 0.2).max(0.0);
        let height = finite(m[3], 0.0).max(ascent + descent);
        Self {
            frame: 0,
            css,
            shaping_css,
            tracking,
            scale,
            size,
            ascent,
            descent,
            height,
            widths: HashMap::new(),
            runs: HashMap::new(),
        }
    }

    fn line_height(&self, multiple: f32) -> f32 {
        let px = if multiple.is_finite() && multiple > 0.0 {
            (multiple * self.size * self.scale).round()
        } else {
            (self.height * self.scale).ceil()
        };
        px.max(1.0) / self.scale
    }

    fn width(&mut self, text: &str) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        if let Some(advance) = self.widths.get_mut(text) {
            advance.used = self.frame;
            return advance.width;
        }
        let mut m = [0.0; 4];
        web::measure(
            text,
            self.shaping_css.as_deref().unwrap_or(&self.css),
            self.tracking,
            &mut m,
        );
        let w = finite(m[0], 0.0).max(0.0);
        if text.len() <= MAX_CACHED_BYTES && self.widths.len() < BUDGET {
            self.widths.insert(
                text.into(),
                Advance {
                    width: w,
                    used: self.frame,
                },
            );
        }
        w
    }

    fn run(&mut self, text: &str) -> Rc<u32> {
        if let Some(run) = self.runs.get(text) {
            return run.clone();
        }
        let run = Rc::new(web::run(text, &self.css, self.tracking, self.scale));
        self.runs.insert(text.into(), run.clone());
        run
    }

    /// Longest fitting grapheme prefix. Grow the search interval from this line's start, not
    /// the end of the paragraph, so wrapping a long word doesn't remeasure its entire tail.
    fn fitting(&mut self, text: &str, width: f32, suffix: &str) -> usize {
        let mut scratch = String::new();
        let mut fits = |n| {
            let prefix = &text[..n];
            if suffix.is_empty() {
                self.width(prefix) <= width
            } else {
                scratch.clear();
                scratch.push_str(prefix);
                scratch.push_str(suffix);
                self.width(&scratch) <= width
            }
        };
        let mut lo = 0usize;
        let mut hi = loop {
            let mut probe = grapheme_start(text, lo.saturating_mul(2).max(32));
            if probe == lo {
                probe = next_grapheme(text, lo);
            }
            if !fits(probe) {
                break probe;
            }
            if probe == text.len() {
                return probe;
            }
            lo = probe;
        };
        while lo + 1 < hi {
            let mut mid = grapheme_start(text, lo + (hi - lo) / 2);
            if mid == lo {
                mid = next_grapheme(&text[..hi], lo);
                if mid == hi {
                    break;
                }
            }
            if fits(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    fn wrap(&mut self, text: &str, width: f32) -> usize {
        let content = text.trim_end();
        if !width.is_finite() || content.is_empty() {
            return text.len();
        }
        let fit = self.fitting(content, width + EPS, "");
        if fit == content.len() {
            return text.len();
        }
        let gap = |c: char| c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}');
        let tail = text[fit..].trim_start_matches(gap);
        if tail.len() < text.len() - fit {
            let at = grapheme_start(text, text.len() - tail.len());
            if at > fit {
                return at;
            }
        }
        for (i, c) in text[..fit].char_indices().rev() {
            if gap(c) || matches!(c, '-' | '\u{2010}' | '\u{200b}') {
                let at = i + c.len_utf8();
                if grapheme_start(text, at) == at {
                    return at;
                }
            }
        }
        if fit == 0 {
            next_grapheme(text, 0)
        } else {
            fit
        }
    }
}

/// Convert the browser's UTF-16 segment offset back to a byte boundary in the same slice.
fn byte_offset(text: &str, mut units: u32) -> usize {
    for (i, c) in text.char_indices() {
        let n = c.len_utf16() as u32;
        if units < n {
            return i;
        }
        units -= n;
    }
    text.len()
}

fn grapheme_start(text: &str, byte: usize) -> usize {
    let at = text.floor_char_boundary(byte.min(text.len()));
    if at == 0 || at == text.len() || text.as_bytes()[at - 1..=at].is_ascii() {
        return at;
    }
    let prefix = &text[..text.ceil_char_boundary(at + 1)];
    let end = prefix.encode_utf16().count() as u32;
    byte_offset(
        prefix,
        web::segment(prefix, end, web::SEGMENT_PREV_GRAPHEME),
    )
    .min(at)
}

fn next_grapheme(text: &str, at: usize) -> usize {
    let rest = &text[at..];
    if rest.as_bytes()[..rest.len().min(2)].is_ascii() {
        return (at + 1).min(text.len());
    }
    let units = web::segment(rest, 0, web::SEGMENT_NEXT_GRAPHEME);
    at + byte_offset(rest, units).max(rest.ceil_char_boundary(1))
}

fn hard_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

fn is_rtl(para: &str) -> bool {
    para.chars().find(|c| c.is_alphabetic()).is_some_and(|c| {
        matches!(c as u32, 0x0590..=0x08ff | 0xfb1d..=0xfdff | 0xfe70..=0xfeff | 0x10800..=0x10fff | 0x1e800..=0x1efff)
    })
}

struct Line {
    start: usize,
    end: usize,
    truncated: Option<String>,
    rtl: bool,
    width: f32,
    x: f32,
}

impl Line {
    fn shown<'a>(&'a self, text: &'a str) -> &'a str {
        self.truncated
            .as_deref()
            .unwrap_or_else(|| text[self.start..self.end].trim_end())
    }

    fn position(&self, advance: f32) -> f32 {
        self.x
            + if self.rtl {
                self.width - advance
            } else {
                advance
            }
    }
}

#[derive(Default)]
struct Carets {
    ends: [Option<(usize, Rect)>; 2],
    hit: Option<(Point, usize)>,
}

struct Block {
    width: f32,
    height: f32,
    lines: Vec<Line>,
    layout: Rc<TextLayout>,
    carets: Option<Box<Carets>>,
    used: u64,
    measured: u64,
    painted: u64,
}

impl Block {
    fn build(text: &str, style: &Style, limit: f32, metrics: &mut Metrics) -> Self {
        let mut lines = Vec::new();
        let mut start = 0;
        let mut width = 0.0_f32;
        'paragraphs: loop {
            let end = text[start..]
                .find(hard_break)
                .map_or(text.len(), |i| start + i);
            let rtl = is_rtl(&text[start..end]);
            loop {
                let rest = &text[start..end];
                let take = metrics.wrap(rest, limit);
                let clamp = lines.len() + 1 == style.lines as usize && start + take < text.len();
                let mut line = Line {
                    start,
                    end: start + take,
                    truncated: None,
                    rtl,
                    width: 0.0,
                    x: 0.0,
                };
                if clamp {
                    let prefix = metrics.fitting(rest.trim_end(), limit + EPS, "…");
                    let prefix = rest[..prefix].trim_end();
                    line.end = start + prefix.len();
                    line.truncated = Some(if metrics.width("…") <= limit + EPS {
                        format!("{prefix}…")
                    } else {
                        String::new()
                    });
                }
                line.width = metrics.width(line.shown(text));
                width = width.max(line.width);
                lines.push(line);
                if clamp {
                    break 'paragraphs;
                }
                start += take;
                if start == end {
                    break;
                }
            }
            if end == text.len() {
                break;
            }
            start = if text[end..].starts_with("\r\n") {
                end + 2
            } else {
                text.ceil_char_boundary(end + 1)
            };
        }
        let box_w = if limit.is_finite() { limit } else { width };
        for line in &mut lines {
            let flush = match (style.text_align, line.rtl) {
                (TextAlign::Start, false) | (TextAlign::End, true) => 0.0,
                (TextAlign::Center, _) => 0.5,
                _ => 1.0,
            };
            let advance = if FULL_LINES.get() && line.truncated.is_none() && !line.rtl {
                metrics.width(&text[line.start..line.end])
            } else {
                line.width
            };
            line.x = flush * (box_w - advance);
        }
        let height = metrics.line_height(style.line_height);
        let size = Size {
            w: (width * metrics.scale - 1e-3).ceil().max(0.0) / metrics.scale,
            h: lines.len() as f32 * height,
        };
        Self {
            width,
            height,
            lines,
            carets: None,
            layout: Rc::new(TextLayout {
                size,
                glyphs: Vec::new(),
            }),
            used: 0,
            measured: 0,
            painted: 0,
        }
    }

    fn draw(&mut self, text: &str, metrics: &mut Metrics) -> Rc<TextLayout> {
        self.painted = metrics.frame;
        if self.layout.glyphs.is_empty()
            && let Some(layout) = Rc::get_mut(&mut self.layout)
        {
            let baseline = (self.height - metrics.ascent - metrics.descent) / 2.0 + metrics.ascent;
            for (i, line) in self.lines.iter().enumerate() {
                let shown = line.shown(text);
                if !shown.is_empty() {
                    let run = metrics.run(shown);
                    layout.glyphs.push(PositionedGlyph {
                        font: *run,
                        glyph: 0,
                        x: line.x,
                        y: i as f32 * self.height + baseline,
                        _lease: run,
                    });
                }
            }
        }
        self.layout.clone()
    }
}

struct Face {
    metrics: Metrics,
    layouts: HashMap<Params, HashMap<Box<str>, Block>>,
}

#[derive(Default)]
struct Cache {
    faces: HashMap<FaceKey, Face>,
    frame: u64,
    generation: u64,
    measuring: bool,
    entries: usize,
    retired: Vec<u32>,
}

impl Cache {
    fn face(&mut self, style: &Style, scale: f32) -> &mut Face {
        let face = self
            .faces
            .entry(FaceKey::new(style, scale))
            .or_insert_with(|| Face {
                metrics: Metrics::new(style, scale),
                layouts: HashMap::new(),
            });
        face.metrics.frame = self.frame;
        face
    }
}

fn cached<R>(
    text: &str,
    style: &Style,
    max_width: Option<f32>,
    scale: f32,
    f: impl FnOnce(&mut Metrics, &mut Block) -> R,
) -> R {
    let width = max_width
        .filter(|v| v.is_finite())
        .map_or(f32::INFINITY, |v| v.max(0.0));
    let params = Params {
        width: width.to_bits(),
        height: style.line_height.to_bits(),
        lines: style.lines,
        align: style.text_align as u8,
    };
    CACHE.with_borrow_mut(|cache| {
        let (frame, generation, measuring) = (cache.frame, cache.generation, cache.measuring);
        let face = cache.face(style, dpr(scale));
        let layouts = face.layouts.entry(params).or_default();
        let mut added = false;
        let block = match layouts.get_mut(text) {
            Some(block) => block,
            None => {
                added = true;
                layouts
                    .entry(text.into())
                    .or_insert_with(|| Block::build(text, style, width, &mut face.metrics))
            }
        };
        block.used = frame;
        if measuring {
            block.measured = generation;
        }
        let result = f(&mut face.metrics, block);
        cache.entries += usize::from(added);
        result
    })
}

pub(crate) fn layout(
    text: &str,
    style: &Style,
    max_width: Option<f32>,
    scale: f32,
) -> Rc<TextLayout> {
    cached(text, style, max_width, scale, |metrics, block| {
        block.draw(text, metrics)
    })
}

pub(crate) fn layout_node(
    _node: Option<(u32, u32)>,
    text: &str,
    style: &Style,
    max_width: Option<f32>,
    scale: f32,
) -> Rc<TextLayout> {
    layout(text, style, max_width, scale)
}

pub(crate) fn measure(text: &str, style: &Style, max_width: Option<f32>, scale: f32) -> Size {
    cached(text, style, max_width, scale, |_, block| block.layout.size)
}

pub(crate) use measure as measure_input;

/// `measure_input` for an editor, whose lines draw plain here.
pub(crate) fn measure_editor(text: &str, style: &Style, _line_style: u16, max_width: Option<f32>, scale: f32) -> Size {
    measure(text, style, max_width, scale)
}

/// Caret on the containing grapheme's start, in CSS points relative to the text origin.
pub(crate) fn caret_at(
    text: &str,
    style: &Style,
    max_width: Option<f32>,
    scale: f32,
    byte: usize,
) -> Rect {
    cached(text, style, max_width, scale, |metrics, block| {
        let carets = block.carets.get_or_insert_with(Box::default);
        for &(offset, rect) in carets.ends.iter().flatten() {
            if offset == byte {
                return rect;
            }
        }
        let i = block.lines.partition_point(|line| line.start <= byte) - 1;
        let line = &block.lines[i];
        let raw = &text[line.start..line.end];
        let b = grapheme_start(raw, byte - line.start);
        let advance = if line.truncated.is_some() && byte > line.end {
            line.width
        } else {
            metrics.width(&raw[..b])
        };
        let rect = Rect::new(
            line.position(advance),
            i as f32 * block.height,
            0.0,
            block.height,
        );
        carets.ends = [Some((byte, rect)), carets.ends[0]];
        rect
    })
}

/// Nearest grapheme boundary as a UTF-8 byte offset; a hard break belongs to the line above.
pub(crate) fn byte_at(
    text: &str,
    style: &Style,
    max_width: Option<f32>,
    scale: f32,
    pos: Point,
) -> usize {
    cached(text, style, max_width, scale, |metrics, block| {
        let carets = block.carets.get_or_insert_with(Box::default);
        if let Some((point, offset)) = carets.hit
            && point == pos
        {
            return offset;
        }
        let i = ((pos.y / block.height) as usize).min(block.lines.len() - 1);
        let line = &block.lines[i];
        let raw = &text[line.start..line.end];
        let x = if line.rtl {
            line.position(0.0) - pos.x
        } else {
            pos.x - line.x
        };
        if x <= 0.0 {
            return line.start;
        }
        let left = metrics.fitting(raw, x, "");
        let right = next_grapheme(raw, left);
        let near = if metrics.width(&raw[..right]) - x < x - metrics.width(&raw[..left]) {
            right
        } else {
            left
        };
        let byte = line.start + near;
        carets.hit = Some((pos, byte));
        byte
    })
}

pub(crate) type AddText<'a> = &'a mut dyn FnMut(&str, &Style);

/// Warm the CSS metrics and natural advances used by the following layout, never the atlas.
pub(crate) fn prepare(each: &mut dyn FnMut(AddText)) {
    each(&mut |text, style| {
        CACHE.with_borrow_mut(|cache| {
            let metrics = &mut cache.face(style, build_scale()).metrics;
            for para in text.split(hard_break) {
                if para.len() <= MAX_CACHED_BYTES {
                    metrics.width(para.trim_end());
                }
            }
        });
    });
}

/// What `prepare_nodes` hands its caller: `AddText` plus the node's `text_memo` entry, if any.
pub(crate) type AddNodeText<'a> = &'a mut dyn FnMut(&str, &Style, Option<&Cell<NodeText>>);

/// The native backend's per-node cache handle. The browser keys layouts by text and style, so
/// there is nothing to remember here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NodeText;

/// A text node paint draws: its tree's serial, its index there, and its `text_memo` entry.
#[derive(Clone, Copy)]
pub(crate) struct TextNode<'a> {
    pub serial: u32,
    pub idx: u32,
    #[allow(dead_code, reason = "shared paint names it; the browser keeps no per-node memo")]
    pub memo: Option<&'a Cell<NodeText>>,
}

/// `prepare_items` batches at least this many strings (as in `text/mod.rs`).
pub(crate) const MIN_BATCH: usize = 8;

/// `prepare` for text nodes; their memo entries are ignored.
pub(crate) fn prepare_nodes(each: &mut dyn FnMut(AddNodeText)) {
    prepare(&mut |add| each(&mut |text, style, _| add(text, style)));
}

/// `prepare_nodes` for an item's leaves. Warming CSS metrics is cheap, so there is no threshold.
pub(crate) fn prepare_items(_strings: usize, each: &mut dyn FnMut(AddNodeText)) {
    prepare_nodes(each);
}

/// `measure` for a text node.
pub(crate) fn measure_node(_memo: Option<&Cell<NodeText>>, text: &str, style: &Style, max_width: Option<f32>, scale: f32) -> Size {
    measure(text, style, max_width, scale)
}

/// Paint's view of a text node's layout.
pub(crate) fn with_layout_node(node: Option<TextNode>, text: &str, style: &Style, max_width: Option<f32>, scale: f32, f: impl FnOnce(&TextLayout)) {
    let laid = layout_node(node.map(|n| (n.serial, n.idx)), text, style, max_width, scale);
    f(&laid)
}

/// `snap_origin` for every pen of one run of text.
pub(crate) fn pen_snapper(size: f32, scale: f32) -> impl Fn(Point) -> Point {
    move |origin| snap_origin(origin, size, scale)
}

/// A fast, well-mixed 64-bit hash of `bytes`: FxHash's word step with a murmur3 finish.
pub(crate) fn fx_hash(bytes: &[u8], seed: u64) -> u64 {
    const K: u64 = 0x517c_c1b7_2722_0a95;
    const LANES_MIN: usize = 64;
    let step = |h: u64, w: u64| (h.rotate_left(5) ^ w).wrapping_mul(K);
    let mut h = seed ^ (bytes.len() as u64).wrapping_mul(K);
    let mut unblocked = bytes;
    if bytes.len() >= LANES_MIN {
        let (blocks, rest) = bytes.as_chunks::<32>();
        let mut lanes = [h, h ^ 0x243f_6a88_85a3_08d3, h ^ 0x1319_8a2e_0370_7344, h ^ 0xa409_3822_299f_31d0];
        for block in blocks {
            for (lane, &w) in lanes.iter_mut().zip(block.as_chunks::<8>().0) {
                *lane = step(*lane, u64::from_le_bytes(w));
            }
        }
        h = step(step(lanes[0], lanes[1]), step(lanes[2], lanes[3]));
        unblocked = rest;
    }
    let (words, rest) = unblocked.as_chunks::<8>();
    match *words {
        [a] => h = step(h, u64::from_le_bytes(a)),
        [a, b] => h = step(step(h, u64::from_le_bytes(a)), u64::from_le_bytes(b)),
        _ => {
            for &w in words {
                h = step(h, u64::from_le_bytes(w));
            }
        }
    }
    if !rest.is_empty() {
        let tail = if bytes.len() >= 8 {
            let last = *bytes.last_chunk::<8>().expect("at least one word");
            u64::from_le_bytes(last) >> ((8 - rest.len()) * 8)
        } else {
            match *rest {
                [a] => u64::from_le_bytes([a, 0, 0, 0, 0, 0, 0, 0]),
                [a, b] => u64::from_le_bytes([a, b, 0, 0, 0, 0, 0, 0]),
                [a, b, c] => u64::from_le_bytes([a, b, c, 0, 0, 0, 0, 0]),
                [a, b, c, d] => u64::from_le_bytes([a, b, c, d, 0, 0, 0, 0]),
                [a, b, c, d, e] => u64::from_le_bytes([a, b, c, d, e, 0, 0, 0]),
                [a, b, c, d, e, f] => u64::from_le_bytes([a, b, c, d, e, f, 0, 0]),
                [a, b, c, d, e, f, g] => u64::from_le_bytes([a, b, c, d, e, f, g, 0]),
                _ => unreachable!(),
            }
        };
        h = step(h, tail);
    }
    fmix(h)
}

const fn fmix(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}

/// A fresh layout advances the retention stamp. Reused subtrees keep the previous stamp.
pub(crate) fn window_layout<R>(window: usize, fresh: bool, f: impl FnOnce() -> R) -> R {
    debug_assert_eq!(window, 0);
    CACHE.with_borrow_mut(|cache| {
        if fresh || cache.generation == 0 {
            cache.generation += 1;
        }
        cache.measuring = true;
    });
    let result = f();
    CACHE.with_borrow_mut(|cache| cache.measuring = false);
    result
}

pub(crate) fn window_closed(window: usize) {
    debug_assert_eq!(window, 0);
    invalidate();
}

/// Invalidate geometry and atlas lookups together, but leave already emitted glyphs drawable
/// until `present` has consumed the scene.
pub(crate) fn invalidate() {
    CACHE.with_borrow_mut(|cache| {
        for (_, face) in cache.faces.drain() {
            cache
                .retired
                .extend(face.metrics.runs.values().map(|id| **id));
        }
        cache.entries = 0;
    });
    crate::layout::measures_changed();
}

/// A resolved span's style for layout and the metrics its font gives.
#[derive(Clone, Copy)]
struct RichSpan {
    style: Style,
    ascent: f32,
    descent: f32,
    lead: f32,
}

struct RichEntryW {
    text: Box<str>,
    node: Style,
    ends: Vec<u32>,
    styles: Vec<Style>,
    limit: f32,
    scale: f32,
    layout: Rc<RichLayout>,
    used: u64,
    measured: u64,
}

#[derive(Default)]
struct RichCache {
    entries: HashMap<u64, RichEntryW>,
}

fn rich_mix(h: u64, v: u64) -> u64 {
    fmix((h.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95))
}

fn rich_hash(text: &str, node: &Style, spans: &[SpanStyle], infos: &[RichSpan], limit: f32, scale: f32) -> u64 {
    let mut h = fx_hash(text.as_bytes(), 0x9e37_79b9_7f4a_7c15);
    h = rich_mix(h, (node.font.0 as u64) << 32 | node.font_size.to_bits() as u64);
    h = rich_mix(h, (node.weight.to_bits() as u64) << 32 | node.tracking.to_bits() as u64);
    h = rich_mix(h, (node.italic as u64) << 32 | (node.lines as u64) << 8 | node.text_align as u64);
    h = rich_mix(h, node.line_height.to_bits() as u64);
    h = rich_mix(h, limit.to_bits() as u64);
    h = rich_mix(h, scale.to_bits() as u64);
    for (sp, info) in spans.iter().zip(infos) {
        h = rich_mix(h, sp.end as u64);
        let st = &info.style;
        h = rich_mix(h, (st.font.0 as u64) << 32 | st.font_size.to_bits() as u64);
        h = rich_mix(h, (st.weight.to_bits() as u64) << 32 | st.tracking.to_bits() as u64);
        h = rich_mix(h, st.italic as u64);
    }
    h
}

fn node_key_style(s: &Style) -> Style {
    Style {
        font: s.font,
        font_size: finite(s.font_size, 13.0).max(0.01),
        weight: finite(s.weight, 400.0),
        italic: s.italic,
        tracking: finite(s.tracking, 0.0),
        line_height: finite(s.line_height, 0.0).max(0.0),
        lines: s.lines,
        text_align: s.text_align,
        ..Style::default()
    }
}

fn span_key_style(node: &Style, sp: &SpanStyle) -> Style {
    let mut s = Style {
        font: node.font,
        font_size: node.font_size,
        weight: node.weight,
        italic: node.italic,
        tracking: node.tracking,
        ..Style::default()
    };
    if let Some(f) = sp.font {
        s.font = f;
    }
    if let Some(v) = sp.size {
        s.font_size = finite(v, 13.0).max(0.01);
    }
    if let Some(w) = sp.weight {
        s.weight = finite(w, 400.0);
    }
    if sp.italic {
        s.italic = true;
    }
    s
}

fn metrics_of(style: &Style, scale: f32) -> (f32, f32, f32, f32) {
    cached("", style, None, scale, |m, _| {
        let lead = (m.height - m.ascent - m.descent).max(0.0);
        (m.ascent, m.descent, lead, m.size)
    })
}

fn span_width(text: &str, style: &Style, scale: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    cached("", style, None, scale, |m, _| m.width(text))
}

fn gap(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

fn trim_end_gap(text: &str, start: usize, end: usize) -> usize {
    start + text[start..end].trim_end_matches(gap).len()
}

/// Width of `text[start..end]` across span pieces.
fn range_width(text: &str, spans: &[SpanStyle], infos: &[RichSpan], scale: f32, start: usize, end: usize) -> f32 {
    if end <= start {
        return 0.0;
    }
    let mut total = 0.0;
    let mut prev = 0usize;
    for (k, sp) in spans.iter().enumerate() {
        let se = sp.end as usize;
        let lo = prev.max(start);
        let hi = se.min(end);
        if hi > lo {
            total += span_width(&text[lo..hi], &infos[k].style, scale);
        }
        prev = se;
        if prev >= end {
            break;
        }
    }
    total
}

/// Longest grapheme prefix of `text[start..end]` whose width, plus `extra`, fits `limit`.
fn fitting_in(text: &str, spans: &[SpanStyle], infos: &[RichSpan], scale: f32, start: usize, end: usize, limit: f32, extra: f32) -> usize {
    if end <= start {
        return start;
    }
    let mut bounds = vec![0usize];
    let slice = &text[start..end];
    let mut at = 0usize;
    while at < slice.len() {
        let next = next_grapheme(slice, at);
        if next <= at {
            break;
        }
        at = next;
        bounds.push(at);
    }
    let fits = |k: usize| -> bool {
        if !limit.is_finite() {
            return true;
        }
        let w = range_width(text, spans, infos, scale, start, start + bounds[k]) + extra;
        w <= limit + EPS
    };
    let mut lo = 0usize;
    let mut hi = bounds.len();
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    start + bounds[lo]
}

struct WLine {
    start: usize,
    end: usize,
    width: f32,
    rtl: bool,
    para_end: usize,
    /// Truncated shown text: `(prefix_end, ellipsis)`; `None` shows `start..end` trimmed.
    truncated: Option<(usize, bool)>,
}

/// Lays out a rich paragraph on the browser: wrap at word boundaries across span pieces, then
/// shape each line's pieces through the normal cached single-style layout.
pub(crate) fn rich_layout(text: &str, spans: &[SpanStyle], style: &Style, max_width: Option<f32>, scale: f32) -> Rc<RichLayout> {
    let limit = max_width.filter(|v| v.is_finite()).map_or(f32::INFINITY, |v| v.max(0.0));
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let node = node_key_style(style);
    let infos: Vec<RichSpan> = spans
        .iter()
        .map(|sp| {
            let st = span_key_style(&node, sp);
            let (ascent, descent, lead, _) = metrics_of(&st, scale);
            RichSpan { style: st, ascent, descent, lead }
        })
        .collect();
    let (frame, generation, measuring) = CACHE.with_borrow(|c| (c.frame, c.generation, c.measuring));
    let h = rich_hash(text, &node, spans, &infos, limit, scale);
    let key_match = |e: &RichEntryW| {
        e.limit == limit
            && e.scale == scale
            && e.node == node
            && e.text.as_ref() == text
            && e.ends.len() == spans.len()
            && e.ends.iter().zip(spans).all(|(a, sp)| *a == sp.end)
            && e.styles.len() == infos.len()
            && e.styles.iter().zip(&infos).all(|(a, b)| *a == b.style)
    };
    let hit = RICH.with_borrow_mut(|rc| {
        if rc.entries.get(&h).is_some_and(key_match) {
            let e = rc.entries.get_mut(&h).expect("just checked");
            e.used = frame;
            if measuring {
                e.measured = generation;
            }
            Some(e.layout.clone())
        } else {
            rc.entries.remove(&h);
            None
        }
    });
    if let Some(layout) = hit {
        return layout;
    }
    let layout = Rc::new(build_rich_layout(text, spans, &node, &infos, limit, scale));
    RICH.with_borrow_mut(|rc| {
        rc.entries.insert(h, RichEntryW {
            text: text.into(),
            node,
            ends: spans.iter().map(|sp| sp.end).collect(),
            styles: infos.iter().map(|i| i.style).collect(),
            limit,
            scale,
            layout: layout.clone(),
            used: frame,
            measured: if measuring { generation } else { 0 },
        });
    });
    layout
}

fn build_rich_layout(text: &str, spans: &[SpanStyle], node: &Style, infos: &[RichSpan], limit: f32, scale: f32) -> RichLayout {
    let s = dpr(scale);
    let (node_asc, node_desc, node_lead, node_size) = metrics_of(node, scale);
    let mut lines: Vec<WLine> = Vec::new();
    let mut start = 0usize;
    loop {
        let end = text[start..].find(hard_break).map_or(text.len(), |i| start + i);
        let rtl = is_rtl(&text[start..end]);
        let para_start = start;
        let para_end = end;
        let mut words: Vec<(usize, usize)> = Vec::new();
        let mut i = para_start;
        while i < para_end {
            let mut j = i;
            while j < para_end {
                let c = text[j..].chars().next().expect("char in range");
                j += c.len_utf8();
                if gap(c) {
                    while j < para_end {
                        let c2 = text[j..].chars().next().expect("char in range");
                        if gap(c2) {
                            j += c2.len_utf8();
                        } else {
                            break;
                        }
                    }
                    break;
                }
                if c == '-' {
                    break;
                }
            }
            words.push((i, j));
            i = j;
        }
        if words.is_empty() {
            lines.push(WLine { start: para_start, end: para_start, width: 0.0, rtl, para_end, truncated: None });
        } else {
            let mut wi = 0usize;
            let mut line_start = para_start;
            let mut line_end = para_start;
            let mut line_w = 0.0f32;
            while wi < words.len() {
                let (ws, we) = words[wi];
                let shown_end = trim_end_gap(text, ws, we);
                let w = range_width(text, spans, infos, scale, ws, shown_end);
                if line_end > line_start && line_w + w > limit + EPS {
                    let trimmed = trim_end_gap(text, line_start, line_end);
                    let lw = range_width(text, spans, infos, scale, line_start, trimmed);
                    lines.push(WLine { start: line_start, end: line_end, width: lw, rtl, para_end, truncated: None });
                    line_start = ws;
                    line_end = ws;
                }
                if w > limit + EPS && line_end == line_start {
                    let fit = fitting_in(text, spans, infos, scale, ws, we, limit, 0.0);
                    let min_one = (ws + next_grapheme(&text[ws..we], 0)).min(we);
                    let take = fit.max(min_one).min(we);
                    let trimmed = trim_end_gap(text, ws, take);
                    let lw = range_width(text, spans, infos, scale, ws, trimmed);
                    lines.push(WLine { start: ws, end: take, width: lw, rtl, para_end, truncated: None });
                    if take == we {
                        wi += 1;
                    } else {
                        words[wi] = (take, we);
                    }
                    line_start = take;
                    line_end = take;
                    line_w = 0.0;
                    continue;
                }
                line_end = we;
                let trimmed = trim_end_gap(text, line_start, line_end);
                line_w = range_width(text, spans, infos, scale, line_start, trimmed);
                wi += 1;
            }
            if line_end > line_start || lines.is_empty() {
                let trimmed = trim_end_gap(text, line_start, line_end);
                let lw = range_width(text, spans, infos, scale, line_start, trimmed);
                lines.push(WLine { start: line_start, end: line_end, width: lw, rtl, para_end, truncated: None });
            }
        }
        if end == text.len() {
            break;
        }
        start = if text[end..].starts_with("\r\n") { end + 2 } else { text.ceil_char_boundary(end + 1) };
    }
    if lines.is_empty() {
        lines.push(WLine { start: 0, end: 0, width: 0.0, rtl: false, para_end: 0, truncated: None });
    }
    if node.lines > 0 && lines.len() > node.lines as usize {
        let k = node.lines as usize - 1;
        let (ls, pe, rtl) = (lines[k].start, lines[k].para_end, lines[k].rtl);
        let ell_w = span_width("\u{2026}", node, scale);
        let rest = &text[ls..pe];
        let content_end = ls + rest.trim_end_matches(gap).len();
        let fits_ell = !limit.is_finite() || ell_w <= limit + EPS;
        let prefix_end = if fits_ell {
            fitting_in(text, spans, infos, scale, ls, content_end, limit, ell_w)
        } else {
            ls
        };
        let (width, truncated) = if fits_ell {
            let pw = range_width(text, spans, infos, scale, ls, prefix_end);
            (pw + ell_w, Some((prefix_end, true)))
        } else {
            (0.0, Some((ls, false)))
        };
        lines.truncate(k);
        lines.push(WLine { start: ls, end: content_end, width, rtl, para_end: pe, truncated });
    }

    let mut heights = Vec::with_capacity(lines.len());
    let mut baselines = Vec::with_capacity(lines.len());
    let mut top = 0.0f32;
    let mut widest = 0.0f32;
    let line_h = node.line_height;
    for l in &lines {
        widest = widest.max(l.width);
        let (asc, desc, lead) = if l.width <= 0.0 && l.truncated.is_some_and(|(_, e)| !e) {
            (node_asc, node_desc, node_lead)
        } else {
            let (mut a, mut d, mut ld) = (0.0f32, 0.0f32, 0.0f32);
            let mut any = false;
            let (sh_start, sh_end, ell) = match l.truncated {
                Some((pe, e)) => (l.start, pe, e),
                None => (l.start, trim_end_gap(text, l.start, l.end), false),
            };
            let mut prev = 0usize;
            for (k, sp) in spans.iter().enumerate() {
                let se = sp.end as usize;
                if se.min(sh_end) > prev.max(sh_start) {
                    let info = infos[k];
                    a = a.max(info.ascent);
                    d = d.max(info.descent);
                    ld = ld.max(info.lead);
                    any = true;
                }
                prev = se;
            }
            if ell {
                a = a.max(node_asc);
                d = d.max(node_desc);
                ld = ld.max(node_lead);
                any = true;
            }
            if any { (a, d, ld) } else { (node_asc, node_desc, node_lead) }
        };
        let (h, baseline) = if line_h > 0.0 {
            let h = ((line_h * node_size * s).round()).max(1.0) / s;
            let baseline = top + (h - (node_asc + node_desc)) / 2.0 + node_asc;
            (h, baseline)
        } else {
            let h = ((asc + desc + lead) * s).ceil().max(1.0) / s;
            let baseline = top + (h - (asc + desc)) / 2.0 + asc;
            (h, baseline)
        };
        heights.push(h);
        baselines.push(baseline);
        top += h;
    }
    let size = Size { w: (widest * s - 1e-3).ceil().max(0.0) / s, h: top };
    let box_w = if limit.is_finite() { limit } else { widest };

    let mut out = RichLayout { size, runs: Vec::new(), glyphs: Vec::new(), leases: Vec::new() };
    for (li, l) in lines.iter().enumerate() {
        let baseline = baselines[li];
        let flush = match (node.text_align, l.rtl) {
            (TextAlign::Start, false) | (TextAlign::End, true) => 0.0,
            (TextAlign::Center, _) => 0.5,
            _ => 1.0,
        };
        let line_x = flush * (box_w - l.width);
        let (sh_start, sh_end, ell) = match l.truncated {
            Some((pe, e)) => (l.start, pe, e),
            None => (l.start, trim_end_gap(text, l.start, l.end), false),
        };
        let mut pen = 0.0f32;
        let mut last_span = spans.partition_point(|sp| sp.end as usize <= l.start).min(spans.len().saturating_sub(1));
        let mut prev = 0usize;
        for (k, sp) in spans.iter().enumerate() {
            let se = sp.end as usize;
            let lo = prev.max(sh_start);
            let hi = se.min(sh_end);
            if hi > lo {
                last_span = k;
                let piece = &text[lo..hi];
                let laid = layout(piece, &infos[k].style, None, scale);
                let g0 = out.glyphs.len() as u32;
                for g in &laid.glyphs {
                    out.glyphs.push(RichGlyph { font: g.font, glyph: g.glyph, x: line_x + pen + g.x, y: baseline });
                }
                let ink_end = trim_end_gap(text, lo, hi);
                let ink_w = range_width(text, spans, infos, scale, lo, ink_end);
                let info = infos[k];
                out.runs.push(Run {
                    span: k as u32,
                    glyphs: g0..out.glyphs.len() as u32,
                    rect: Rect::new(line_x + pen, baseline - info.ascent, ink_w, info.ascent + info.descent),
                    baseline,
                    line: li as u32,
                });
                pen += range_width(text, spans, infos, scale, lo, hi);
                out.leases.push(laid);
            }
            prev = se;
            if prev >= sh_end {
                break;
            }
        }
        if ell {
            let laid = layout("\u{2026}", node, None, scale);
            let g0 = out.glyphs.len() as u32;
            for g in &laid.glyphs {
                out.glyphs.push(RichGlyph { font: g.font, glyph: g.glyph, x: line_x + pen + g.x, y: baseline });
            }
            let ell_w = span_width("\u{2026}", node, scale);
            out.runs.push(Run {
                span: last_span as u32,
                glyphs: g0..out.glyphs.len() as u32,
                rect: Rect::new(line_x + pen, baseline - node_asc, ell_w, node_asc + node_desc),
                baseline,
                line: li as u32,
            });
            out.leases.push(laid);
        }
    }
    out
}

/// `measure_rich` for a rich paragraph: its layout's size.
pub(crate) fn measure_rich(text: &str, spans: &[SpanStyle], style: &Style, max_width: Option<f32>, scale: f32) -> Size {
    rich_layout(text, spans, style, max_width, scale).size
}

/// Called after `present`. Retain two frames under pressure and periodically age out idle
/// layouts even below budget. A run shared by other layouts stays live until its last lease.
pub(crate) fn end_frame() {
    CACHE.with_borrow_mut(|cache| {
        for id in cache.retired.drain(..) {
            web::drop_run(id);
        }
        let frame = cache.frame;
        cache.frame += 1;
        let pressure = cache.entries > BUDGET || cache.faces.len() > BUDGET;
        if !pressure && !cache.frame.is_multiple_of(16) {
            return;
        }
        let ttl = if pressure { 2 } else { 16 };
        cache.faces.retain(|_, face| {
            face.layouts.retain(|_, layouts| {
                layouts.retain(|_, block| {
                    if frame - block.painted >= ttl
                        && let Some(layout) = Rc::get_mut(&mut block.layout)
                    {
                        layout.glyphs.clear();
                    }
                    let keep = block.measured != 0 && block.measured == cache.generation;
                    let live = frame - block.used < if keep { ttl * 2 } else { ttl };
                    cache.entries -= usize::from(!live);
                    live
                });
                !layouts.is_empty()
            });
            face.metrics.runs.retain(|_, id| {
                let live = Rc::strong_count(id) > 1;
                if !live {
                    web::drop_run(**id);
                }
                live
            });
            face.metrics
                .widths
                .retain(|_, advance| frame - advance.used < ttl);
            !face.layouts.is_empty()
                || !face.metrics.runs.is_empty()
                || frame - face.metrics.frame < ttl
        });
        let generation = cache.generation;
        RICH.with_borrow_mut(|rc| {
            let rich_ttl = if rc.entries.len() > 64 { 2 } else { 16 };
            rc.entries.retain(|_, e| {
                (e.measured != 0 && e.measured == generation) || frame - e.used < rich_ttl
            });
        });
    });
}
