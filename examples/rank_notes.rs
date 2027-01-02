//! Rank notes by relevance times freshness. Run with `cargo run --example rank_notes`.
use plato_temporal_validity::TemporalValidity;

fn main() {
    const DAY: u64 = 24 * 3600;
    let today = 100 * DAY;
    // (note, relevance to the question, day it was written)
    let notes = [
        ("Engine oil changed", 0.90, 20),
        ("Engine oil looks dark", 0.80, 98),
        ("Engine oil filter ordered", 0.70, 80),
    ];

    let mut ranked: Vec<(f64, &str, f64)> = notes
        .iter()
        .map(|&(text, relevance, day)| {
            // Full weight for 7 days, then fading for 30.
            let mut age = TemporalValidity::new(day * DAY).with_window(7 * DAY, 30 * DAY);
            age.advance(today - day * DAY);
            (relevance * age.decay_factor(), text, age.decay_factor())
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));

    for (score, text, freshness) in ranked {
        println!("{score:.2}  {text}  (freshness {freshness:.2})");
    }
}
