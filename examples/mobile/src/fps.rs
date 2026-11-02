//! The live frame-rate pill: what the display link is really doing, drawn on every painted frame.

use coffee::*;
use std::time::Instant;

/// How many frames the pill's trace shows.
const FPS_BARS: usize = 20;
/// How many frame intervals the ring holds: the trace's 20 and the average's own behind them.
const FPS_RING: usize = 30;
/// How many of the newest intervals the frame rate is averaged over: a fifth of a second at 120 Hz,
/// long enough to be a rate and short enough that one dropped refresh still shows in it.
const FPS_AVERAGE: usize = 24;
/// How many of the newest frames decide whether the stream is clean.
const FPS_RECENT: usize = 15;
/// A gap this long between painted frames, in milliseconds, is the display link waking from idle
/// rather than a frame that took that long: it says nothing about the frame rate.
const FPS_WAKE: f32 = 250.0;
/// Frames a stream has to draw before the pill reports it: one frame after a pause is not a rate.
const FPS_SETTLED: usize = 3;
/// One refresh of a 120 Hz panel, and of a 60 Hz one, in milliseconds: the VSync cadence the readout
/// snaps onto and the trace is scaled against.
const FRAME_120: f32 = 1000.0 / 120.0;
const FRAME_60: f32 = 1000.0 / 60.0;
/// An interval this short can only be a 120 Hz panel's: a 60 Hz one never presents twice in 10.5 ms.
const FAST_PANEL: f32 = 10.5;
/// An average this close to the panel's own period, in milliseconds and with nothing missed, is shown
/// as the panel's rate.
const SNAP: f32 = 2.2;
/// A frame this long after the one before it missed a refresh of a 120 Hz panel.
const HICCUP: f32 = 14.0;

/// What the pill says after one frame: the rate and the frame time on the glass, the trace behind
/// them, and what the dot's colour is decided from. A plain value, so reading it takes nothing from
/// the heap.
#[derive(Clone, Copy, Default)]
pub struct Readout {
    fps: f32,
    ms: f32,
    /// The newest frame times, oldest first, in milliseconds; zero where a stream hasn't run yet.
    trace: [f32; FPS_BARS],
    /// Whether the panel is one that runs at 120 Hz.
    fast: bool,
    /// How many of the newest frames missed their refresh.
    hiccups: usize,
}

/// The frame intervals the pill draws. Written by its `canvas` closure, which runs on every painted
/// frame and nowhere else: no render, no layout, one repaint of a 150×28 pt pill, and no allocation.
#[derive(Default)]
pub struct FpsRing {
    last: Option<Instant>,
    /// Milliseconds each of the last frames took, in a ring: `head` is the next slot to write and
    /// `filled` says how many are real yet.
    bars: [f32; FPS_RING],
    head: usize,
    filled: usize,
    /// The rate and frame time last reported, kept through an idle so waking doesn't blank the pill.
    fps: f32,
    ms: f32,
    /// Whether a 120 Hz frame has ever been seen: the panel is a property of the display rather than
    /// of the stream, so a stream that later halves doesn't start calling a ProMotion screen 60 Hz.
    fast: bool,
    /// Whether the frame just painted came after a pause. What it drew is still on the glass, so the
    /// trace and the readout stay as they were; the window behind them starts again on the frame
    /// that shows a stream has begun.
    woke: bool,
    /// The trace the pill drew last: what stays on the glass until a new stream has drawn a trace of
    /// its own. One or two frames after a pause are not a trace, as they are not a frame rate.
    shown: [f32; FPS_BARS],
}

impl FpsRing {
    /// How the frame being painted now compares with the last one.
    fn sample(&mut self) -> Readout {
        let now = Instant::now();
        let dt = self
            .last
            .map(|last| now.duration_since(last).as_secs_f32() * 1000.0);
        self.last = Some(now);
        match dt {
            Some(dt) => self.push(dt),
            None => self.readout(),
        }
    }

    /// One frame `dt` milliseconds after the last, and what the pill says after it.
    fn push(&mut self, dt: f32) -> Readout {
        if dt <= 0.0 || dt >= FPS_WAKE {
            self.woke = true;
            return self.readout();
        }
        if self.woke {
            self.head = 0;
            self.filled = 0;
            self.bars = [0.0; FPS_RING];
            self.woke = false;
        }
        self.bars[self.head] = dt;
        self.head = (self.head + 1) % FPS_RING;
        self.filled = (self.filled + 1).min(FPS_RING);
        self.readout()
    }

    /// The `i`th newest interval in the ring.
    fn newest(&self, i: usize) -> f32 {
        self.bars[(self.head + FPS_RING - 1 - i) % FPS_RING]
    }

    /// What the panel is running at: one refresh of a ProMotion screen, or of a 60 Hz one.
    fn period(&self) -> f32 {
        if self.fast { FRAME_120 } else { FRAME_60 }
    }

    /// What the pill reads now: the rate over the newest `FPS_AVERAGE` frames, snapped to the panel's
    /// own cadence unless a frame missed a refresh, and the trace of the newest `FPS_BARS`.
    fn readout(&mut self) -> Readout {
        let live = self.filled;
        if live < FPS_SETTLED {
            return Readout {
                fps: self.fps,
                ms: self.ms,
                trace: self.shown,
                fast: self.fast,
                hiccups: 0,
            };
        }
        let mut trace = [0.0; FPS_BARS];
        let newest = live.min(FPS_BARS);
        for (i, dt) in trace[FPS_BARS - newest..].iter_mut().enumerate() {
            *dt = self.newest(newest - 1 - i);
        }
        self.shown = trace;
        let window = live.min(FPS_AVERAGE);
        let (mut sum, mut fast) = (0.0, 0usize);
        for i in 0..window {
            let dt = self.newest(i);
            sum += dt;
            fast += usize::from(dt < FAST_PANEL);
        }
        if fast >= 2 {
            self.fast = true;
        }
        let period = self.period();
        let mut refreshes = 0usize;
        for i in 0..window {
            refreshes += ((self.newest(i) / period).round() as usize).max(1);
        }
        let missed = refreshes.saturating_sub(window);
        let avg = sum / window as f32;
        let ms = if missed == 0 && (avg - period).abs() <= SNAP {
            period
        } else {
            avg
        };
        self.ms = ms;
        self.fps = if ms > 0.0 { 1000.0 / ms } else { 0.0 };
        let recent = live.min(FPS_RECENT);
        let hiccups = (0..recent).filter(|i| self.newest(*i) > HICCUP).count();
        Readout {
            fps: self.fps,
            ms,
            trace,
            fast: self.fast,
            hiccups,
        }
    }
}

thread_local! {
    static FPS: std::cell::RefCell<FpsRing> =
        const { std::cell::RefCell::new(FpsRing { last: None, bars: [0.0; FPS_RING], head: 0, filled: 0, fps: 0.0, ms: 0.0, fast: false, woke: false, shown: [0.0; FPS_BARS] }) };
    /// The readout's strokes, kept between frames: the whole `120FPS 8.3MS` is one stroked path, so
    /// the pill is four draw calls a frame and leaves nothing on the heap.
    static FPS_PATH: std::cell::RefCell<Path> = std::cell::RefCell::new(Path::new());
}

/// The live frame-rate pill's readout: `120FPS 8.3MS` and a trace of the last frames, in `ink` over
/// the Liquid Glass slab the pill is made of, at the bottom right just above the tab bar. A `canvas`,
/// so it runs on every painted frame — scroll, coast, spring, canvas — for no render and no
/// allocation, and asks for no frame of its own, so a settled screen still draws nothing at all.
pub fn paint_fps(c: &mut Canvas, b: Rect, ink: Color) {
    let readout = FPS.with_borrow_mut(FpsRing::sample);
    let (fps, ms) = (readout.fps, readout.ms);
    let dot = fps_colour(fps, readout.hiccups, readout.fast);
    c.circle(
        Point {
            x: b.x + 13.0,
            y: b.y + b.h / 2.0,
        },
        3.6,
        dot,
    );
    let mut x = b.x + 23.0;
    FPS_PATH.with_borrow_mut(|path| {
        path.clear();
        let s = 1.05;
        let mut put = |ch: char| {
            glyph(path, ch, Point { x, y: b.y + 9.5 }, s);
            x += 5.9 * s;
        };
        let rate = fps.round().clamp(0.0, 999.0) as u32;
        if rate >= 100 {
            put(digit(rate / 100));
        }
        if rate >= 10 {
            put(digit(rate / 10 % 10));
        }
        put(digit(rate % 10));
        for ch in "FPS ".chars() {
            put(ch);
        }
        let tenths = (ms.clamp(0.0, 99.9) * 10.0).round() as u32;
        if tenths >= 100 {
            put(digit(tenths / 100));
        }
        put(digit(tenths / 10 % 10));
        put('.');
        put(digit(tenths % 10));
        for ch in "MS".chars() {
            put(ch);
        }
        c.stroke_with(path, &Stroke::new(1.35).cap(Cap::Round), ink);
    });
    let period = if readout.fast { FRAME_120 } else { FRAME_60 };
    let (right, bottom, width) = (b.x + b.w - 8.0, b.y + 20.0, 34.0);
    let mut trace = [Point { x: 0.0, y: 0.0 }; FPS_BARS];
    for (i, p) in trace.iter_mut().enumerate() {
        let h = trace_height(readout.trace[i], period);
        *p = Point {
            x: right - width + i as f32 * (width / FPS_BARS as f32),
            y: bottom - h,
        };
    }
    c.round_polyline(&trace, 1.2, dot.alpha(0.9));
}

/// How tall one frame's bar in the trace is: one refresh of the panel's budget is its floor and two
/// its ceiling, so a single missed vsync fills the trace and a healthy stream draws a flat line.
fn trace_height(dt: f32, period: f32) -> f32 {
    let used = if dt > 0.0 {
        ((dt - period) / period).clamp(0.0, 1.0)
    } else {
        0.0
    };
    1.5 + used * 9.5
}

/// The status dot: green when the stream holds the panel's own rate with nothing missed, amber when
/// it holds most of it or misses a refresh, red below that. The panel's rate is the bar, so a 60 Hz
/// screen is green at 60 while a ProMotion one has to reach 116 to be.
fn fps_colour(fps: f32, hiccups: usize, fast: bool) -> Color {
    let (green, amber) = if fast { (116.0, 90.0) } else { (57.0, 45.0) };
    if fps >= green && (!fast || hiccups == 0) {
        rgb(0x30d158)
    } else if fps >= amber {
        rgb(0xff9f0a)
    } else {
        rgb(0xff453a)
    }
}

/// `d` as the character `0`–`9`.
fn digit(d: u32) -> char {
    char::from(b'0' + (d % 10) as u8)
}

/// Which of a seven-segment digit's strokes a character uses, a=1 top, b=2 upper right, c=4 lower
/// right, d=8 bottom, e=16 lower left, f=32 upper left, g=64 middle. `0`–`9`, and the letters a
/// seven-segment readout can spell. Space draws nothing and only advances.
fn mask_of(ch: char) -> u8 {
    match ch {
        '0' => 0b011_1111,
        '1' => 0b000_0110,
        '2' => 0b101_1011,
        '3' => 0b100_1111,
        '4' => 0b110_0110,
        '5' => 0b110_1101,
        '6' => 0b111_1101,
        '7' => 0b000_0111,
        '8' => 0b111_1111,
        '9' => 0b110_1111,
        'F' => 0b111_0001,
        'P' => 0b111_0011,
        'S' => 0b110_1101,
        _ => 0,
    }
}

/// Stroke `i` of a seven-segment digit, on a 5×9 grid.
fn stroke_of(i: u8) -> ((f32, f32), (f32, f32)) {
    match i {
        0 => ((1.0, 0.0), (4.0, 0.0)),
        1 => ((4.0, 0.4), (4.0, 4.2)),
        2 => ((4.0, 4.8), (4.0, 8.6)),
        3 => ((1.0, 9.0), (4.0, 9.0)),
        4 => ((1.0, 4.8), (1.0, 8.6)),
        5 => ((1.0, 0.4), (1.0, 4.2)),
        _ => ((1.0, 4.5), (4.0, 4.5)),
    }
}

/// One character's strokes on a 5×9 grid, `at` its top-left, scaled by `s`, added to `path` as its
/// own subpaths: stroked together they are one shape, one draw call, and round caps make every end
/// crisp at any scale, with no font and no glyph cache.
fn glyph(path: &mut Path, ch: char, at: Point, s: f32) {
    let p = |x: f32, y: f32| Point {
        x: at.x + x * s,
        y: at.y + y * s,
    };
    match ch {
        '.' => {
            path.move_to(p(2.0, 8.6));
            path.line_to(p(2.2, 8.6));
            return;
        }
        'M' => {
            let m = [
                p(1.0, 9.0),
                p(1.0, 0.0),
                p(2.5, 4.6),
                p(4.0, 0.0),
                p(4.0, 9.0),
            ];
            path.move_to(m[0]);
            for q in &m[1..] {
                path.line_to(*q);
            }
            return;
        }
        _ => {}
    }
    let mask = mask_of(ch);
    for i in 0..7u8 {
        if mask & (1 << i) != 0 {
            let ((ax, ay), (bx, by)) = stroke_of(i);
            path.move_to(p(ax, ay));
            path.line_to(p(bx, by));
        }
    }
}
