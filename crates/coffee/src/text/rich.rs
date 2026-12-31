//! Rich-text shaping on CoreText: one attributed string with a font and a private span attribute
//! per piece, broken into lines and positioned into the shared `RichLayout` paint draws.

use super::font::{self, Fonts};
use super::shape;
use super::{LayoutParams, TextSystem, mix, fx_hash};
use crate::geom::{Rect, Size};
use crate::node::SpanStyle;
use crate::rich::{RichGlyph, RichLayout, Run};
use crate::style::{Font, Style, TextAlign};
use crate::sys::cf::CfString;
use crate::sys::ct::{CtFont, CtLine, CtTypesetter};
use std::ops::Range;
use std::rc::Rc;

/// A resolved face of a rich paragraph: a node's or a span's, after overrides and placeholder
/// substitution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RichFace {
    pub end: u32,
    pub font: Font,
    pub size: u32,
    pub weight: u32,
    pub italic: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RichParams {
    width: u32,
    scale: u32,
    line_height: u32,
    lines: u16,
    align: TextAlign,
}

impl RichParams {
    fn of(style: &Style, max_width: Option<f32>, scale: f32) -> RichParams {
        let p = LayoutParams::of(style, max_width, scale);
        RichParams {
            width: p.max_width.map_or(u32::MAX, f32::to_bits),
            scale: p.scale.to_bits(),
            line_height: p.line_height.to_bits(),
            lines: p.lines,
            align: p.align,
        }
    }
}

/// One cached rich paragraph: its resolved inputs, the typesetter and the font instances it holds
/// references to, and up to four layouts at different widths and parameters.
pub(super) struct RichEntry {
    text: String,
    node: RichFace,
    faces: Vec<RichFace>,
    tracking: u32,
    stroke: u32,
    /// The node's instance followed by each span's, one reference each.
    ids: Vec<u32>,
    /// Fallback instances CoreText chose for runs, one reference each.
    fallbacks: Vec<u32>,
    ts: CtTypesetter,
    layouts: Vec<(RichParams, Rc<RichLayout>)>,
    used: u32,
    kept: u32,
}

impl RichEntry {
    fn matches(&self, text: &str, node: RichFace, faces: &[RichFace], tracking: u32, stroke: u32) -> bool {
        self.node == node
            && self.tracking == tracking
            && self.stroke == stroke
            && self.faces.len() == faces.len()
            && self.faces.iter().zip(faces).all(|(a, b)| a == b)
            && self.text == text
    }

    fn evict(self, fonts: &mut Fonts) {
        let RichEntry { ids, fallbacks, ts, .. } = self;
        for id in ids.into_iter().chain(fallbacks) {
            fonts.release(id);
        }
        if fonts.trash.typesetters.len() < 256 {
            fonts.trash.typesetters.push(ts);
        }
    }
}

fn retire_line(line: CtLine, fonts: &mut Fonts) {
    if fonts.trash.lines.len() < 256 {
        fonts.trash.lines.push(line);
    }
}

struct Line {
    ct: Option<CtLine>,
    start16: usize,
    width: f32,
    rtl: bool,
    hard_break: bool,
    token: bool,
}

impl TextSystem {
    pub(super) fn rich_layout(&mut self, text: &str, spans: &[SpanStyle], style: &Style, max_width: Option<f32>, scale: f32) -> Rc<RichLayout> {
        let params = RichParams::of(style, max_width, scale);
        let finite = |v: f32, d: f32| if v.is_finite() { v } else { d };
        let node_size = finite(style.font_size, 13.0).max(0.01);
        let node_weight = finite(style.weight, 400.0);
        let node_italic = style.italic;
        let node_tracking = finite(style.tracking, 0.0);
        let node_stroke = finite(style.stroke, 0.0).max(0.0);
        let node_real = style.font;
        let node_font = if self.fonts.ready(node_real, self.epoch) { node_real } else { font::PLACEHOLDER };
        let node = RichFace { end: 0, font: node_font, size: node_size.to_bits(), weight: node_weight.to_bits(), italic: node_italic };
        self.rich_faces.clear();
        for sp in spans {
            let size = sp.size.map_or(node_size, |v| finite(v, 13.0).max(0.01));
            let weight = sp.weight.map_or(node_weight, |v| finite(v, 400.0));
            let italic = node_italic || sp.italic;
            let real = sp.font.unwrap_or(node_real);
            let font = if self.fonts.ready(real, self.epoch) { real } else { font::PLACEHOLDER };
            self.rich_faces.push(RichFace { end: sp.end, font, size: size.to_bits(), weight: weight.to_bits(), italic });
        }
        let tracking = node_tracking.to_bits();
        let stroke = node_stroke.to_bits();
        let mut h = fx_hash(text.as_bytes(), 0x9e37_79b9_7f4a_7c15);
        h = mix(h, (node.font.0 as u64) << 32 | node.size as u64);
        h = mix(h, (node.weight as u64) << 1 | node.italic as u64);
        h = mix(h, (tracking as u64) << 32 | stroke as u64);
        for f in &self.rich_faces {
            h = mix(h, (f.end as u64) << 32 | f.font.0 as u64);
            h = mix(h, (f.size as u64) << 32 | f.weight as u64);
            h = mix(h, f.italic as u64);
        }
        let hit = self.rich.get(&h).is_some_and(|e| e.matches(text, node, &self.rich_faces, tracking, stroke));
        if hit {
            let e = self.rich.get_mut(&h).expect("just found");
            e.used = self.epoch;
            if self.measuring != 0 {
                e.kept = self.measuring;
            }
            if let Some((_, l)) = e.layouts.iter().find(|(p, _)| *p == params) {
                return l.clone();
            }
        } else {
            if let Some(old) = self.rich.remove(&h) {
                old.evict(&mut self.fonts);
            }
            let mut ids = Vec::with_capacity(1 + self.rich_faces.len());
            let node_id = self.fonts.instance(node_font, node_size, node_weight, node_italic, node_stroke);
            ids.push(node_id);
            for f in &self.rich_faces {
                ids.push(self.fonts.instance(f.font, f32::from_bits(f.size), f32::from_bits(f.weight), f.italic, node_stroke));
            }
            let cts: Vec<CtFont> = ids.iter().map(|&id| self.fonts.get(id).expect("instance just made").font.clone()).collect();
            let cf = CfString::new(text);
            let n16 = cf.len16();
            let mut ranges = Vec::with_capacity(self.rich_faces.len());
            let (mut prev, mut prev_byte) = (0usize, 0usize);
            for f in &self.rich_faces {
                let end_byte = f.end as usize;
                let end = prev + text[prev_byte..end_byte].encode_utf16().count();
                ranges.push(prev..end);
                prev = end;
                prev_byte = end_byte;
            }
            let refs: Vec<(Range<usize>, &CtFont)> = if ranges.is_empty() {
                vec![(0..n16, &cts[0])]
            } else {
                ranges.iter().enumerate().map(|(i, r)| (r.clone(), &cts[1 + i])).collect()
            };
            let last16 = text.chars().next_back().map_or(0, |c| c.len_utf16());
            let kern_len = if node_tracking != 0.0 { n16 - last16 } else { 0 };
            let ts = CtTypesetter::with_fonts(&cf, &refs, node_tracking as f64, kern_len);
            self.rich.insert(h, RichEntry {
                text: text.to_string(),
                node,
                faces: self.rich_faces.clone(),
                tracking,
                stroke,
                ids,
                fallbacks: Vec::new(),
                ts,
                layouts: Vec::new(),
                used: self.epoch,
                kept: if self.measuring != 0 { self.measuring } else { 0 },
            });
        }
        let (layout, new_fallbacks) = self.build_rich_layout(h, text, params);
        let rc = Rc::new(layout);
        {
            let TextSystem { rich, fonts, .. } = self;
            let e = rich.get_mut(&h).expect("entry just made or found");
            for id in new_fallbacks {
                if e.fallbacks.contains(&id) {
                    fonts.release(id);
                } else {
                    e.fallbacks.push(id);
                }
            }
            if e.layouts.len() >= 4 {
                e.layouts.remove(0);
            }
            e.layouts.push((params, rc.clone()));
        }
        rc
    }

    fn build_rich_layout(&mut self, key: u64, text: &str, params: RichParams) -> (RichLayout, Vec<u32>) {
        let TextSystem { rich, fonts, .. } = self;
        let e = rich.get(&key).expect("rich entry");
        let max_w = (params.width != u32::MAX).then(|| f32::from_bits(params.width));
        let scale = f32::from_bits(params.scale);
        let lh_mult = f32::from_bits(params.line_height);
        let align = params.align;
        let max_lines = params.lines as usize;
        let stroke = f32::from_bits(e.stroke);
        let node_size = f32::from_bits(e.node.size);
        let ts = &e.ts;
        let n16 = text.encode_utf16().count();
        let node_id = e.ids[0];
        let (node_asc, node_desc, node_lead, node_ct) = {
            let inst = fonts.get(node_id).expect("live node instance");
            (inst.ascent, inst.descent, inst.leading, inst.font.clone())
        };
        let span_cts: Vec<CtFont> = e.ids[1..].iter().map(|&id| fonts.get(id).expect("live span instance").font.clone()).collect();
        let span_metrics: Vec<(f32, f32, f32)> = e.ids[1..]
            .iter()
            .map(|&id| {
                let inst = fonts.get(id).expect("live span instance");
                (inst.ascent, inst.descent, inst.leading)
            })
            .collect();
        let spans_n = e.faces.len();
        let byte_map: Vec<usize> = if text.is_ascii() {
            Vec::new()
        } else {
            let mut m = Vec::with_capacity(n16 + 1);
            for (b, c) in text.char_indices() {
                m.push(b);
                if c.len_utf16() == 2 {
                    m.push(b);
                }
            }
            m.push(text.len());
            m
        };
        let byte_at = |u: usize| -> usize {
            if byte_map.is_empty() { u.min(text.len()) } else { byte_map[u.min(n16)] }
        };
        let line_first_span = |ct: &CtLine, start16: usize| -> usize {
            if spans_n == 0 {
                return 0;
            }
            let by_run = ct.runs().find_map(|r| r.span()).map(|s| s as usize);
            let by_byte = e.faces.partition_point(|f| f.end as usize <= byte_at(start16));
            by_run.unwrap_or(by_byte).min(spans_n - 1)
        };

        let mut lines: Vec<Line> = Vec::new();
        let mut start16 = 0usize;
        while start16 < n16 {
            let len = ts.suggest_line_break(start16, 1e9).clamp(1, n16 - start16);
            let end16 = start16 + len;
            let para = &text[byte_at(start16)..byte_at(end16)];
            let hard_break = para.chars().next_back().is_some_and(shape::is_break);
            let rtl = shape::is_rtl(para);
            let ct = ts.line(start16, len);
            let width = shape::content_width(Some(&ct));
            if let Some(w) = max_w
                && width > w + shape::EPS
            {
                let mut at = start16;
                while at < end16 {
                    let n = ts.suggest_line_break(at, (w + shape::EPS) as f64).clamp(1, end16 - at);
                    let l_end = at + n;
                    let lct = ts.line(at, n);
                    let lw = shape::content_width(Some(&lct));
                    lines.push(Line { ct: Some(lct), start16: at, width: lw, rtl, hard_break: l_end == end16 && hard_break, token: false });
                    at = l_end;
                }
            } else {
                lines.push(Line { ct: Some(ct), start16, width, rtl, hard_break, token: false });
            }
            start16 = end16;
        }
        if lines.last().is_none_or(|l| l.hard_break) {
            let rtl = lines.last().is_some_and(|l| l.rtl);
            lines.push(Line { ct: None, start16: n16, width: 0.0, rtl, hard_break: false, token: false });
        }

        if max_lines > 0 && lines.len() > max_lines {
            let (last_start, last_width, last_rtl, last_hard) = {
                let l = &lines[max_lines - 1];
                (l.start16, l.width, l.rtl, l.hard_break)
            };
            let token = CtLine::single("\u{2026}", &node_ct);
            let token_w = token.bounds().width as f32;
            let fit = last_width + token_w + shape::EPS;
            let limit = match max_w {
                Some(w) if !last_hard => w,
                Some(w) => w.min(fit),
                None => fit,
            };
            let new_line = if last_start < n16 {
                let rest = ts.line(last_start, n16 - last_start);
                let cut = rest.truncated(limit as f64, &token).unwrap_or(rest);
                let w = shape::content_width(Some(&cut));
                Line { ct: Some(cut), start16: last_start, width: w, rtl: last_rtl, hard_break: false, token: true }
            } else {
                Line { ct: None, start16: n16, width: 0.0, rtl: last_rtl, hard_break: false, token: false }
            };
            lines.truncate(max_lines - 1);
            lines.push(new_line);
        }

        let mut heights = Vec::with_capacity(lines.len());
        let mut baselines = Vec::with_capacity(lines.len());
        let mut top = 0.0f32;
        let mut widest = 0.0f32;
        for l in &lines {
            widest = widest.max(l.width);
            let (asc, desc, lead) = if let Some(ct) = &l.ct {
                let (mut a, mut d, mut ld) = (0.0f32, 0.0f32, 0.0f32);
                let mut any = false;
                let mut prev_span = line_first_span(ct, l.start16);
                if spans_n > 0 {
                    for run in ct.runs() {
                        let sp = run.span().map(|s| s as usize).unwrap_or(prev_span).min(spans_n - 1);
                        prev_span = sp;
                        let (sa, sd, sl) = span_metrics[sp];
                        a = a.max(sa);
                        d = d.max(sd);
                        ld = ld.max(sl);
                        any = true;
                    }
                }
                if l.token {
                    a = a.max(node_asc);
                    d = d.max(node_desc);
                    ld = ld.max(node_lead);
                    any = true;
                }
                if any { (a, d, ld) } else { (node_asc, node_desc, node_lead) }
            } else {
                (node_asc, node_desc, node_lead)
            };
            let (h, baseline) = if lh_mult > 0.0 {
                let h = (lh_mult * node_size * scale).round().max(1.0) / scale;
                let baseline = top + (h - (node_asc + node_desc)) / 2.0 + node_asc;
                (h, baseline)
            } else {
                let h = ((asc + desc + lead) * scale).ceil().max(1.0) / scale;
                let baseline = top + (h - (asc + desc)) / 2.0 + asc;
                (h, baseline)
            };
            heights.push(h);
            baselines.push(baseline);
            top += h;
        }
        let size = Size { w: shape::ceil_px(widest, scale), h: top };
        let box_w = max_w.unwrap_or(widest);

        let mut layout = RichLayout {
            size,
            runs: Vec::new(),
            glyphs: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            leases: Vec::new(),
        };
        let mut new_fallbacks: Vec<u32> = Vec::new();
        let (mut scratch_glyphs, mut scratch_positions, mut scratch_indices) = (Vec::new(), Vec::new(), Vec::new());
        for (li, l) in lines.iter().enumerate() {
            let Some(ct) = &l.ct else { continue };
            let baseline = baselines[li];
            let flush = shape::flush(align, l.rtl);
            let line_x = if l.rtl {
                ct.pen_offset_for_flush(flush, box_w as f64) as f32
            } else {
                flush as f32 * (box_w - l.width)
            };
            let mut last_span = line_first_span(ct, l.start16);
            if spans_n == 0 {
                continue;
            }
            for run in ct.runs() {
                let run_span = run.span();
                let span = run_span.map(|s| s as usize).unwrap_or(last_span).min(spans_n - 1);
                last_span = span;
                let primary = &span_cts[span];
                let fallback = run.fallback_font(primary).filter(|f| !f.cf().equal(primary.cf()));
                let (id, (a, d)) = match fallback {
                    Some(f) => {
                        let id = fonts.instance_for(&f, stroke);
                        new_fallbacks.push(id);
                        let inst = fonts.get(id).expect("fallback instance");
                        (id, (inst.ascent, inst.descent))
                    }
                    None => (e.ids[1 + span], (span_metrics[span].0, span_metrics[span].1)),
                };
                let (ids, positions) = run.glyph_data(&mut scratch_glyphs, &mut scratch_positions);
                let indices = run.index_data(&mut scratch_indices);
                let g0 = layout.glyphs.len() as u32;
                for (&g, pos) in ids.iter().zip(positions) {
                    if g != shape::DELETED_GLYPH {
                        layout.glyphs.push(RichGlyph {
                            font: id,
                            glyph: g,
                            x: line_x + pos.x as f32,
                            y: baseline - pos.y as f32,
                        });
                    }
                }
                let (mut s16, mut e16) = (usize::MAX, 0usize);
                let mut valid = false;
                for &idx in indices {
                    if idx >= 0 && (idx as usize) <= n16 {
                        let u = idx as usize;
                        valid = true;
                        s16 = s16.min(u);
                        e16 = e16.max(u);
                    }
                }
                let (lo, hi) = if run.is_rtl() || run_span.is_none() || !(valid && s16 < n16) {
                    let mut min_pos = f32::INFINITY;
                    for p in positions {
                        min_pos = min_pos.min(p.x as f32);
                    }
                    if !min_pos.is_finite() {
                        min_pos = 0.0;
                    }
                    (min_pos, min_pos + run.typographic_width() as f32)
                } else {
                    let sb = byte_at(s16);
                    let eb0 = byte_at(e16.min(n16 - 1));
                    let len16 = text[eb0..].chars().next().map_or(1, |c| c.len_utf16());
                    let char_end = (e16 + len16).min(n16);
                    let eb = byte_at(char_end);
                    let slice = &text[sb..eb];
                    let trimmed = slice.trim_end_matches(char::is_whitespace);
                    let tend = s16 + trimmed.encode_utf16().count();
                    let a = ct.offset_for_index(s16) as f32;
                    let b = ct.offset_for_index(tend) as f32;
                    (a.min(b), a.max(b))
                };
                layout.runs.push(Run {
                    span: span as u32,
                    glyphs: g0..layout.glyphs.len() as u32,
                    rect: Rect::new(line_x + lo, baseline - a, hi - lo, a + d),
                    baseline,
                    line: li as u32,
                });
            }
        }
        for l in lines {
            if let Some(ct) = l.ct {
                retire_line(ct, fonts);
            }
        }
        (layout, new_fallbacks)
    }

    /// Drops rich paragraphs whose file font unloaded, and past 64 entries those unused for two
    /// epochs and not kept by an open window layout.
    pub(super) fn evict_rich(&mut self) {
        let TextSystem { rich, fonts, unloaded, window_layouts, epoch, .. } = self;
        let over = rich.len() > 64;
        let gone = |font: Font| unloaded.binary_search(&font.0).is_ok();
        for (_, e) in rich.extract_if(|_, e| {
            let font_gone = gone(e.node.font) || e.faces.iter().any(|f| gone(f.font));
            let stale = over
                && epoch.wrapping_sub(e.used) >= 2
                && (e.kept == 0 || !window_layouts.contains(&e.kept));
            font_gone || stale
        }) {
            e.evict(fonts);
        }
    }

    /// Drops every rich paragraph not kept by an open window layout.
    pub(super) fn trim_idle_rich(&mut self) {
        let TextSystem { rich, fonts, window_layouts, .. } = self;
        for (_, e) in rich.extract_if(|_, e| e.kept == 0 || !window_layouts.contains(&e.kept)) {
            e.evict(fonts);
        }
    }
}

/// Lays out a rich paragraph through the text system's cache.
pub(crate) fn rich_layout(text: &str, spans: &[SpanStyle], style: &Style, max_width: Option<f32>, scale: f32) -> Rc<RichLayout> {
    super::with_text(|t| t.rich_layout(text, spans, style, max_width, scale))
}
