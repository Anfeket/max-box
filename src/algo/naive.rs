use crate::{BitGrid, Rect};

pub fn find(g: &BitGrid) -> Option<Rect> {
    let w = g.width();
    let h = g.height();
    if w < 2 || h < 2 {
        return None;
    }

    let mut best: Option<Rect> = None;

    for y1 in 0..h - 1 {
        for x1 in 0..w - 1 {
            for y2 in (y1 + 1)..h {
                for x2 in (x1 + 1)..w {
                    if !borders_all_filled(g, x1, y1, x2, y2) {
                        continue;
                    }

                    let r = Rect::from_corners(x1, y1, x2, y2);
                    if is_better(&r, &best) {
                        best = Some(r);
                    }
                }
            }
        }
    }

    best
}

#[inline]
fn borders_all_filled(g: &BitGrid, x1: usize, y1: usize, x2: usize, y2: usize) -> bool {
    // Top edge
    for x in x1..=x2 {
        if !g.get(y1, x) {
            return false;
        }
    }
    // Bottom edge
    for x in x1..=x2 {
        if !g.get(y2, x) {
            return false;
        }
    }
    // Left edge (excluding corners, already checked by top/bottom)
    for y in (y1 + 1)..y2 {
        if !g.get(y, x1) {
            return false;
        }
    }
    // Right edge (excluding corners)
    for y in (y1 + 1)..y2 {
        if !g.get(y, x2) {
            return false;
        }
    }
    true
}

#[inline]
fn is_better(candidate: &Rect, best: &Option<Rect>) -> bool {
    match best {
        None => true,
        Some(b) => {
            let ca = candidate.area();
            let ba = b.area();

            // Tiebreaker
            if ca != ba {
                return ca > ba;
            }
            if candidate.y() != b.y() {
                return candidate.y() < b.y();
            }
            if candidate.x() != b.x() {
                return candidate.x() < b.x();
            }
            false
        }
    }
}
