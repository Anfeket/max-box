use crate::{BitGrid, Rect};

pub fn render_grid(grid: &BitGrid) -> String {
    let mut output = String::new();
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.get(x, y) {
                output.push('█');
            } else {
                output.push(' ');
            }
        }
        if y < grid.height() - 1 {
            output.push('\n');
        }
    }
    output
}

const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

pub fn render_grid_with_rect(grid: &BitGrid, rect: &Rect) -> String {
    let mut output = String::new();
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let in_border = (x == rect.x() || x == rect.x2()) && (y >= rect.y() && y <= rect.y2())
                || (y == rect.y() || y == rect.y2()) && (x >= rect.x() && x <= rect.x2());
            if in_border {
                output.push_str(GREEN);
                output.push('█');
                output.push_str(RESET);
            } else if grid.get(x, y) {
                output.push('█');
            } else {
                output.push(' ');
            }
        }
        if y < grid.height() - 1 {
            output.push('\n');
        }
    }
    output
}
