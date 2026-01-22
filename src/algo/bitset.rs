use crate::{BitGrid, Rect};

pub fn find(g: &BitGrid) -> Option<Rect> {
    let w = g.width();
    let h = g.height();
    if w < 2 || h < 2 {
        return None;
    }

    let down = compute_down_len(g);

    let words = g.words_per_row();
    let mut best: Option<Rect> = None;
    let mut best_area: usize = 0;

    // Iterate over top row
    for y1 in 0..h - 1 {
        // Iterate over bottom row, optionally try larger heights first:
        for y2 in (y1 + 1)..h {
            let height = y2 - y1 + 1;

            // Prune: even full width can't beat best
            if height * w <= best_area {
                continue;
            }

            let row1 = g.row_words(y1);
            let row2 = g.row_words(y2);

            // Scan contiguous 1-bit runs in the AND-mask
            let mut run_start: Option<usize> = None; // column index

            for wi in 0..words {
                let mut m = row1[wi] & row2[wi];

                // Mask out bits beyond width in the last word
                if wi == words - 1 {
                    let rem = w & 63;
                    if rem != 0 {
                        let mask = (1u64 << rem) - 1;
                        m &= mask;
                    }
                }

                // Process word bits from LSB to MSB
                while m != 0 {
                    // First set bit
                    let tz = m.trailing_zeros() as usize;
                    let bitpos = wi * 64 + tz;

                    // If we're not in a run, this starts one (maybe after zeros)
                    if run_start.is_none() {
                        run_start = Some(bitpos);
                    }

                    // Clear this bit and keep going; we need to detect gaps.
                    m &= m - 1;

                    // The approach above (clearing set bits) loses gap info.
                    // Instead, we want run scanning by contiguous bits. So we
                    // use a different approach below.
                }

                // We will do contiguous run scanning differently:
                // handled after the loop by a proper word scan.
            }

            // Proper contiguous scan: iterate columns by word, but detect runs
            // using bit tricks (this is the "simple, correct" approach).
            // It is still fast enough because we work word-wise and skip zeros.
            let mut col = 0usize;
            while col < w {
                let wi = col >> 6;
                let mut m = row1[wi] & row2[wi];

                // Apply width mask if last word
                if wi == words - 1 {
                    let rem = w & 63;
                    if rem != 0 {
                        let mask = (1u64 << rem) - 1;
                        m &= mask;
                    }
                }

                // Shift out bits before `col` inside this word
                let in_word = col & 63;
                m &= !0u64 << in_word;

                if m == 0 {
                    // No set bits in the remainder of this word; jump to next word boundary.
                    col = (wi + 1) * 64;
                    continue;
                }

                // Start of next run is first set bit
                let start = wi * 64 + m.trailing_zeros() as usize;

                // Now find end of the run (contiguous ones).
                // Take bits from start to end inside this word; may continue to next words.
                let mut end = start;

                // First, extend within current word
                {
                    let wi2 = start >> 6;
                    let bit2 = start & 63;
                    let mut m2 = row1[wi2] & row2[wi2];
                    if wi2 == words - 1 {
                        let rem = w & 63;
                        if rem != 0 {
                            let mask = (1u64 << rem) - 1;
                            m2 &= mask;
                        }
                    }
                    // drop bits before start
                    m2 >>= bit2;

                    // Count leading ones in m2 (from LSB upward after shift)
                    let ones = (!m2).trailing_zeros() as usize; // count of consecutive 1s
                    end = start + ones - 1;
                }

                // Continue into following full words if the run hits the word boundary
                while end + 1 < w && ((end + 1) & 63) == 0 {
                    let wi3 = (end + 1) >> 6;
                    let mut m3 = row1[wi3] & row2[wi3];
                    if wi3 == words - 1 {
                        let rem = w & 63;
                        if rem != 0 {
                            let mask = (1u64 << rem) - 1;
                            m3 &= mask;
                        }
                    }
                    if m3 == !0u64 {
                        end += 64;
                    } else {
                        // extend with leading ones starting at bit 0
                        let ones = (!m3).trailing_zeros() as usize;
                        end += ones;
                        break;
                    }
                }

                // Candidate widest span in this run:
                if end > start {
                    let width = end - start + 1;
                    let area = width * height;

                    if area > best_area {
                        // Validate vertical borders at endpoints
                        if down[y1 * w + start] as usize >= height
                            && down[y1 * w + end] as usize >= height
                        {
                            let r = Rect::from_corners(start, y1, end, y2);
                            best_area = area;
                            best = Some(r);
                        } else {
                            // FULLY CORRECT extension:
                            // If endpoints fail, you can search for inner endpoints within
                            // [start..=end] whose down_len >= height.
                            //
                            // For correctness, you'd find the leftmost and rightmost columns
                            // in this run that satisfy down_len>=height, and then maximize
                            // width among valid pairs.
                            //
                            // See note below in `find_best_pair_in_run`.
                            let r2 = find_best_pair_in_run(
                                &down,
                                w,
                                y1,
                                height,
                                start,
                                end,
                                best_area,
                            );
                            if let Some(r2) = r2 {
                                best_area = r2.area();
                                best = Some(r2);
                            }
                        }
                    }
                }

                // Continue scanning after this run
                col = end + 1;
            }
        }
    }

    best
}

/// FULLY CORRECT helper:
/// Within a horizontal run [x_start..=x_end] where top/bottom borders are filled,
/// find the best (x1,x2) such that down_len at both endpoints >= height.
/// Returns a rectangle only if it beats `best_area`.
fn find_best_pair_in_run(
    down: &[u16],
    w: usize,
    y1: usize,
    height: usize,
    x_start: usize,
    x_end: usize,
    best_area: usize,
) -> Option<Rect> {
    // Collect candidate columns in this run that have sufficient down run.
    // For performance: do a two-pointer scan without allocating.
    let row_off = y1 * w;

    let mut left = x_start;
    let mut right = x_end;

    // Move left to first valid
    while left <= x_end && (down[row_off + left] as usize) < height {
        left += 1;
    }
    // Move right to last valid
    while right >= x_start && (down[row_off + right] as usize) < height {
        if right == 0 {
            break;
        }
        right -= 1;
    }

    if left >= right {
        return None;
    }

    // Best width is simply right-left (widest valid endpoints).
    // But if those endpoints are valid, that’s maximal within the run.
    let width = right - left + 1;
    let area = width * height;
    if area <= best_area {
        return None;
    }

    Some(Rect::from_corners(left, y1, right, y1 + height - 1))
}

pub fn compute_down_len(g: &BitGrid) -> Vec<u16> {
    let w = g.width();
    let h = g.height();
    let mut down = vec![0u16; w * h];

    if w == 0 || h == 0 {
        return down;
    }

    // Bottom row
    let last_y = h - 1;
    for x in 0..w {
        down[last_y * w + x] = if g.get(x, last_y) { 1 } else { 0 };
    }

    // From second-last row up to top
    for y in (0..last_y).rev() {
        let base = y * w;
        let below = (y + 1) * w;
        for x in 0..w {
            down[base + x] = if g.get(x, y) {
                down[below + x] + 1
            } else {
                0
            };
        }
    }

    down
}
