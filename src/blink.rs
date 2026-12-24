// Separate, irregular slots keep fixed groups from blinking in unison.
// The stride changes each round so the same neighbours don't always follow.
fn noise(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    (x >> 8) as f32 / 16777216.
}
pub fn group(t: f32, member: u32, count: u32) -> bool {
    let cycle = 4.6;
    let round = (t / cycle).floor() as u32;
    // 7, 11 and 13 are prime, so each nonzero stride visits every slot.
    let stride = 1 + (noise(round + 123) * (count - 1) as f32) as u32;
    let slot = (member * stride + round * 3) % count;
    let width = cycle / count as f32;
    let key = round.wrapping_mul(79) + member;
    let start = slot as f32 * width + 0.06 + noise(key + 319) * (width - 0.24);
    let elapsed = t % cycle - start;
    elapsed >= 0. && elapsed < 0.11 + 0.05 * noise(key + 13)
}
pub fn ball(t: f32, id: u32) -> bool {
    let period = 2.85 + 2.55 * noise(id.wrapping_add(762));
    let offset = period * noise(id.wrapping_add(16));
    let round = ((t + offset) / period) as u32;
    let onset = 0.35 + noise(id.wrapping_add(round.wrapping_mul(593))) * 0.94;
    let age = (t + offset) % period - onset;
    (0.0..0.135).contains(&age)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_take_turns() {
        for n in [7, 11, 13] {
            let mut seen = vec![false; n as usize];
            for frame in 0..(60 * 120) {
                let mut shut = 0;
                for i in 0..n {
                    if group(frame as f32 / 60., i, n) {
                        seen[i as usize] = true;
                        shut += 1;
                    }
                }
                assert!(shut <= 1);
            }
            assert!(seen.iter().all(|v| *v));
        }
    }
    #[test]
    fn fruit_have_distinct_timing() {
        let patterns: std::collections::HashSet<_> = (1..=100)
            .map(|id| {
                let frames: Vec<_> = (0..1200).filter(|i| ball(*i as f32 / 60., id)).collect();
                assert!(!frames.is_empty());
                frames
            })
            .collect();
        assert_eq!(patterns.len(), 100);
    }
}
