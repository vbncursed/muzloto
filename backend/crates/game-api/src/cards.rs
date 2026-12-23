use std::sync::LazyLock;

static CARDS: LazyLock<Vec<Vec<u32>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("cards.json")).expect("invalid printed card deck")
});

pub fn card(number: u32) -> Vec<u32> {
    number
        .checked_sub(1)
        .and_then(|i| CARDS.get(i as usize))
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn deck_matches_40_distinct_balanced_paper_cards() {
        let mut counts = [0; 91];
        let mut layouts = HashSet::new();
        assert_eq!(CARDS.len(), 40);
        for id in 1..=40 {
            let mut cells = card(id);
            assert_eq!(cells.len(), 36);
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), 36);
            for &n in &cells {
                assert!((1..=90).contains(&n));
                counts[n as usize] += 1;
            }
            assert!(layouts.insert(cells));
        }
        assert!(counts[1..].iter().all(|n| *n == 16));
        assert!(card(0).is_empty() && card(41).is_empty());
    }
}
