use game_api::v1::Seat;
use std::collections::HashSet;

const SIDE: usize = 6;

fn won(card: &[u32], marked: &HashSet<u32>, round: u32) -> bool {
    let line = |start: usize, step: usize| {
        (0..SIDE).all(|offset| marked.contains(&card[start + step * offset]))
    };
    let horizontal = (0..SIDE).any(|row| line(row * SIDE, 1));
    let vertical = || (0..SIDE).any(|column| line(column, SIDE));
    let diagonal = || line(0, SIDE + 1) || line(SIDE - 1, SIDE - 1);
    horizontal && (round < 2 || vertical()) && (round < 3 || diagonal())
}

pub(crate) fn winners(players: &[Seat], drawn: &[u32], round: u32) -> Vec<Seat> {
    let marked = drawn.iter().copied().collect();
    players
        .iter()
        .filter(|s| won(&game_api::card(s.card), &marked, round))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_row_and_column_requires_all_six_positions() {
        let card = (1..=36).collect::<Vec<_>>();
        for row in card.as_chunks::<6>().0 {
            let mut marked: HashSet<_> = row.iter().copied().collect();
            assert!(won(&card, &marked, 1));
            marked.remove(&row[0]);
            assert!(!won(&card, &marked, 1));
        }
        for start in 1..=6 {
            let mut marked = (31..=36).collect::<HashSet<_>>();
            marked.extend((start..=36).step_by(6));
            assert!(won(&card, &marked, 2));
            marked.remove(&start);
            assert!(!won(&card, &marked, 2));
        }
    }

    #[test]
    fn each_round_requires_all_previous_lines_and_one_of_two_diagonals() {
        let card = (1..=36).collect::<Vec<_>>();
        let mut marked = (1..=6).collect::<HashSet<_>>();
        assert!(won(&card, &marked, 1));
        assert!(!won(&card, &marked, 2));
        marked.extend([7, 13, 19, 25, 31]);
        assert!(won(&card, &marked, 2));
        assert!(!won(&card, &marked, 3));
        for diagonal in [[8, 15, 22, 29, 36], [11, 16, 21, 26, 31]] {
            let mut full = marked.clone();
            full.extend(diagonal);
            assert!(won(&card, &full, 3));
            full.remove(&3);
            assert!(!won(&card, &full, 3));
            full.insert(3);
            full.remove(&7);
            assert!(!won(&card, &full, 3));
        }
    }
    #[test]
    fn all_matching_players_win_even_with_previous_prizes() {
        let players: Vec<_> = (1..=40)
            .map(|card| Seat {
                card,
                ..Default::default()
            })
            .collect();
        let drawn: Vec<_> = (1..=90).collect();
        for round in 1..=3 {
            assert_eq!(winners(&players, &drawn, round), players);
        }
    }
}
