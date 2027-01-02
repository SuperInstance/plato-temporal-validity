# plato-temporal-validity

Gives a piece of information a shelf life. A record counts in full for a while,
then loses weight through a grace period, then expires. Use it to stop old answers,
readings or search results from ranking level with fresh ones.

No dependencies. Times are whole seconds from any starting point you choose.

## Quick start

```toml
[dependencies]
plato-temporal-validity = "0.2"
```

```rust
use plato_temporal_validity::{TemporalValidity, ValidityState};

// Made at second 0. Full weight for 60 s, then fades over the next 20 s.
let mut note = TemporalValidity::new(0).with_window(60, 20);

note.advance(60); // the clock is at 60
assert!(note.is_valid());
assert_eq!(note.decay_factor(), 1.0);

note.advance(15); // 75: three quarters of the way through the grace period
assert_eq!(note.state(), ValidityState::Grace);
assert_eq!(note.decay_factor(), 0.25);

note.advance(6); // 81: past both
assert!(note.is_expired());
assert_eq!(note.decay_factor(), 0.0);

note.refresh(81); // checked again and still true: the clock starts over
assert!(note.is_valid());
```

## How it works

- **Each record holds its own clock**, in the field `now`. Nothing reads the system
  time. Call `advance(seconds)` to move it on, or set `now` yourself.
- **Full weight** while the age is at most the validity window.
- **Grace** after that, up to and including window plus grace. The weight falls in a
  straight line from 1 to 0.
- **Expired** after that. The weight is 0.
- **Age** counts from the last `refresh`, or from creation.
- Without `with_window`, the window is 7 days and the grace period 30 days.

## API

| Call | Result |
|---|---|
| `TemporalValidity::new(now: u64)` | a record made at `now` |
| `.with_window(validity: u64, grace: u64)` | the same record with these two lengths, in seconds |
| `.advance(seconds: u64)` | moves the clock forward |
| `.refresh(now: u64)` | the record was confirmed at `now`; its age restarts, and the clock moves up to `now` if it was behind |
| `.record_evidence(now: u64)` | something supported it at `now`; its age does not restart |
| `.is_valid()`, `.in_grace()`, `.is_expired()` | `bool`; exactly one is true |
| `.state()` | the same as a `ValidityState`: `Valid`, `Grace` or `Expired` |
| `.age()`, `.evidence_age()` | seconds, `u64` |
| `.decay_factor()` | weight from 1.0 down to 0.0, `f64` |
| `.evidence_bonus()` | 1.0 for evidence right now, halving every validity window |
| `.temporal_score()` | `decay_factor * (1 + evidence_bonus / 2)`, so at most 1.5 |

`cargo run --example rank_notes` ranks a few notes by relevance times freshness.

## Where it fits

It is part of the PLATO crates, where a stored piece of knowledge is called a tile.
It works on its own.

- [plato-room-search](https://github.com/SuperInstance/plato-room-search) finds records by keyword. Multiply its score by `temporal_score()`.
- [plato-tile-scorer](https://github.com/SuperInstance/plato-tile-scorer) scores a record from several signals.
- [newest-only](https://github.com/SuperInstance/newest-only) is the strict version for live sensors: a reading is either recent enough or gone, with no fading.

See [CHANGELOG.md](CHANGELOG.md) for changes.

## License

MIT
