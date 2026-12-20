//! Almost Pair / Triple at a box-line intersection. The two flanks
//! constrain the same set of N digits, in opposite directions.
use super::*;

pub(in crate::techniques) fn almost<const N: u32>(b: &Board) -> Option<Deduction> {
    let open = places(b, crate::board::ALL);
    for (box_id, &region) in HOUSE.iter().enumerate().skip(18) {
        if (open & region).count_ones() < 4 {
            continue;
        }
        for (line_id, &line) in HOUSE.iter().enumerate().take(18) {
            if (open & line & region).count_ones() < 2 {
                continue;
            }
            for (a, h) in [(box_id, line_id), (line_id, box_id)] {
                let flank = open & HOUSE[a] & !HOUSE[h];
                for als in subsets(flank).filter(|s| s.count_ones() == N - 1) {
                    if let Some(s) = prove::<N>(b, a, h, als) {
                        return Some(s);
                    }
                }
            }
        }
    }
    None
}

fn prove<const N: u32>(b: &Board, a: usize, h: usize, als: u128) -> Option<Deduction> {
    let ds = union(b, als);
    if ds.count_ones() != N {
        return None;
    }
    let positions = places(b, ds);
    let middle = positions & HOUSE[a] & HOUSE[h];
    let ahs = positions & HOUSE[h] & !HOUSE[a];
    if middle.count_ones() < 2 || ahs.count_ones() != N - 1 || union(b, ahs) & ds != ds {
        return None;
    }
    // In a, N-1 cells consume distinct digits of ds, leaving at most one
    // for the intersection. In h, all N are still required but only N-1
    // cells outside the intersection can take them. Hence exactly one
    // goes in the middle; both flanks are saturated.
    let mut out = remove(b, positions & HOUSE[a] & !HOUSE[h] & !als, ds);
    out.extend(remove(b, ahs, !ds));
    let kind = if N == 2 { "almostPair" } else { "almostTriple" };
    let mut s = step(kind, middle, ds, out)?;
    s.pattern.extend(members(ahs));
    s.pattern.extend(members(als));
    s.unit = Some(a);
    s.target = Some(h);
    s.proof().groups = vec![
        proof_group(b, ProofRole::Base, als, ds).houses([a]),
        proof_group(b, ProofRole::Cover, ahs, ds).houses([h]),
        proof_group(b, ProofRole::Bridge, middle, ds),
    ];
    Some(s)
}
