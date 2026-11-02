//! The feed's stories and the gallery's cards: formatted once at launch, so a scrolling frame only
//! builds nodes.

/// How many rows the feed's virtualized list holds.
pub const FEED_ROWS: usize = 10_000;
/// How many cards the gallery's masonry holds.
pub const CARDS: usize = 2_000;
/// The samples a card's sparkline is drawn from: on the stack, so scrolling the wall allocates nothing.
pub const CARD_SAMPLES: usize = 10;
/// The height of a feed row, and of a row of the hosted list.
pub const ROW_H: f32 = 78.0;

pub const CATEGORIES: [&str; 7] = [
    "All", "For You", "Design", "Code", "Photos", "Music", "Sport",
];
pub const WORDS: [&str; 10] = [
    "Espresso",
    "Doppio",
    "Flat White",
    "Ristretto",
    "Cold Brew",
    "Americano",
    "Macchiato",
    "Chemex",
    "Siphon",
    "Lungo",
];
pub const ICONS: [&str; 8] = [
    "bolt.fill",
    "paintpalette.fill",
    "camera.macro",
    "waveform",
    "flame.fill",
    "leaf.fill",
    "sparkles",
    "crown.fill",
];
pub const NOUNS: [&str; 6] = ["bar", "roastery", "grinder", "roast", "cafe", "lab"];
pub const PLACES: [&str; 6] = [
    "Shoreditch",
    "Kreuzberg",
    "the Mission",
    "Shibuya",
    "Vesterbro",
    "Le Marais",
];
pub const ANGLES: [&str; 6] = [
    "The quiet case for slower pours",
    "What 98 degrees really changes",
    "A field guide to flat whites",
    "Six grinders, one afternoon",
    "Your scale matters more than your machine",
    "The unglamorous truth about filters",
];

/// One row of the feed. Everything it shows is formatted once, at launch.
pub struct StoryRow {
    pub title: String,
    pub deck: String,
    pub meta: String,
    pub amp: String,
    pub initial: String,
    pub icon: &'static str,
    pub tag: u8,
    pub unread: bool,
    pub hidden: bool,
    pub hue: f32,
    pub lower: String,
}

/// One card of the photo wall: an aspect ratio masonry reads, and the data its canvas draws.
pub struct Card {
    pub hue: f32,
    pub ratio: f32,
    pub title: String,
    pub meta: String,
    pub icon: &'static str,
    pub spark: [f32; CARD_SAMPLES],
}

/// Ten thousand stories, each with the text and the shape it shows for the life of the app.
pub fn seed_rows() -> Vec<StoryRow> {
    (0..FEED_ROWS)
        .map(|i| {
            let word = WORDS[i % WORDS.len()];
            let title = format!("{word} #{}", i + 1);
            let deck = format!(
                "{} — a {} in {}",
                ANGLES[i % ANGLES.len()],
                NOUNS[(i / 3) % NOUNS.len()],
                PLACES[(i / 7) % PLACES.len()]
            );
            let meta = format!("{} · {} min read", CATEGORIES[1 + i % 6], 2 + (i * 3) % 47);
            let amp = format!("{:02}:{:02}", 7 + (i / 60) % 12, (i * 7) % 60);
            StoryRow {
                lower: format!("{title} {deck}").to_lowercase(),
                initial: word[..1].to_string(),
                title,
                deck,
                meta,
                amp,
                icon: ICONS[i % ICONS.len()],
                tag: 1 + (i % 6) as u8,
                unread: i % 5 == 0,
                hidden: false,
                hue: (i as f32 * 0.0137).fract(),
            }
        })
        .collect()
}

/// Two thousand cards, each with its own aspect ratio and sparkline.
pub fn seed_cards() -> Vec<Card> {
    (0..CARDS)
        .map(|i| {
            let mut spark = [0.0f32; CARD_SAMPLES];
            for (k, v) in spark.iter_mut().enumerate() {
                *v = ((i as f32 * 0.13 + k as f32 * 0.91).sin() * 0.5 + 0.5).clamp(0.06, 0.94);
            }
            Card {
                hue: (i as f32 * 0.0071).fract(),
                ratio: 0.62 + ((i as f32 * 0.37).sin() * 0.5 + 0.5) * 0.8,
                title: format!("{} {}", WORDS[i % WORDS.len()], 100 + i % 900),
                meta: format!(
                    "{} · {} likes",
                    PLACES[(i / 11) % PLACES.len()],
                    12 + (i * 13) % 980
                ),
                icon: ICONS[(i / 2) % ICONS.len()],
                spark,
            }
        })
        .collect()
}
