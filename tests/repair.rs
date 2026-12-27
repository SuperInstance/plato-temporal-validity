use plato_temporal_validity::{TemporalStore, TemporalTile, TemporalValidity, ValidityState};

#[test]
fn a_zero_window_scores_without_nan_and_sorts() {
    let mut store = TemporalStore::new();
    for id in ["a", "b"] {
        let mut t = TemporalTile::new(id, "", 100);
        t.validity = TemporalValidity::new(100).with_window(0, 10);
        assert_eq!(t.validity.evidence_bonus(), 1.0);
        store.add(t);
    }
    assert_eq!(store.top_k(2).len(), 2);
}

#[test]
fn a_nan_score_ranks_last() {
    let mut store = TemporalStore::new();
    let mut bad = TemporalTile::new("bad", "", 1);
    bad.base_score = f64::NAN;
    store.add(bad);
    store.add(TemporalTile::new("good", "", 1));
    assert_eq!(store.top_k(1)[0].id, "good");
}

#[test]
fn huge_windows_do_not_overflow() {
    let mut tv = TemporalValidity::new(0).with_window(u64::MAX, 10);
    tv.advance(u64::MAX);
    assert!(!tv.in_grace() && !tv.is_expired());
    assert_eq!(tv.state(), ValidityState::Valid);
}

#[test]
fn refresh_with_a_later_time_moves_the_clock() {
    let mut tv = TemporalValidity::new(100).with_window(100, 100);
    tv.refresh(1000);
    tv.advance(500);
    assert_eq!((tv.age(), tv.state()), (500, ValidityState::Expired));
    let mut tv = TemporalValidity::new(100);
    tv.record_evidence(1000);
    tv.advance(500);
    assert_eq!(tv.evidence_age(), 500);
}
