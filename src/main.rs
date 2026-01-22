use std::io::{Read, Write};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use std::{error::Error, io};

use clap::{Parser, Subcommand, ValueEnum};
use max_box::render;
use max_box::{BitGrid, algo::AlgoKind};

#[derive(Parser)]
#[command(version, long_about = None)]
struct Cli {
    /// Algorithm to use
    #[arg(short, long, value_enum, default_value_t = AlgoArg::Bitset)]
    algorithm: AlgoArg,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate a random grid and find the largest rectangle
    Random {
        width: usize,
        height: usize,
        #[arg(default_value_t = 0.5)]
        density: f64,
    },

    /// Load a grid from stdin and find the largest rectangle
    Load,

    /// Find the largest rectangle by generating random grids and return the best found
    Search {
        width: usize,
        height: usize,
        #[arg(default_value_t = 0.5)]
        density: f64,
    },
}

#[derive(ValueEnum, Clone)]
enum AlgoArg {
    Naive,
    RunLength,
    Bitset,
    #[cfg(feature = "simd")]
    BitsetSimd,
}
impl From<&AlgoArg> for AlgoKind {
    fn from(arg: &AlgoArg) -> Self {
        match arg {
            AlgoArg::Naive => AlgoKind::Naive,
            AlgoArg::RunLength => AlgoKind::RunLength,
            AlgoArg::Bitset => AlgoKind::Bitset,
            #[cfg(feature = "simd")]
            AlgoArg::BitsetSimd => AlgoKind::BitsetSimd,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let algo: AlgoKind = (&cli.algorithm).into();

    match cli.command {
        Command::Random {
            width,
            height,
            density,
        } => {
            let grid = BitGrid::random(width, height, density);
            solve(&grid, algo);
        }
        Command::Load => {
            let lines = read_lines_from_stdin()?;
            let grid = BitGrid::from_lines(&lines)?;
            solve(&grid, algo);
        }
        Command::Search {
            width,
            height,
            density,
        } => {
            let render_interval = Duration::from_millis(500);
            run_search(width, height, density, algo);
        }
    }

    Ok(())
}

fn solve(grid: &BitGrid, algo: AlgoKind) {
    let start = Instant::now();
    let result = algo.find(grid);
    let duration = start.elapsed();

    println!("algorithm={:?} elapsed={:?}", algo, duration);
    match result {
        Some(rect) => {
            let grid_txt = render::render_grid_with_rect(grid, &rect);
            println!("{grid_txt}");
            println!(
                "Found rectangle at x={} y={} width={} height={} area={}",
                rect.x(),
                rect.y(),
                rect.width(),
                rect.height(),
                rect.area()
            );
        }
        None => {
            println!("No rectangle found");
        }
    }
}

fn read_lines_from_stdin() -> io::Result<Vec<String>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    Ok(buf
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect())
}

enum RenderMsg {
    Frame { grid: String, status: String },
    Status { status: String },
}

const CLEAR_LINE: &str = "\x1b[2K";

fn run_search(width: usize, height: usize, density: f64, algo: AlgoKind) {
    const RENDER_INTERVAL: f64 = 0.25;

    let (tx, rx) = mpsc::channel::<RenderMsg>();
    let _render_handle = thread::spawn(move || render_loop(rx));

    let mut best_area = 0usize;
    let mut iter: u64 = 0;
    let start = Instant::now();
    let mut last_render = start;

    loop {
        iter += 1;

        let grid = BitGrid::random(width, height, density);
        let rect = algo.find(&grid);

        if let Some(r) = rect {
            let area = r.area();
            if area > best_area {
                best_area = area;

                let grid_txt = render::render_grid_with_rect(&grid, &r);
                let status = format!(
                    "NEW BEST | iter={} | area={} | {:.1}s | x1={} y1={} x2={} y2={}\n",
                    iter,
                    best_area,
                    start.elapsed().as_secs_f64(),
                    r.x(),
                    r.y(),
                    r.x2(),
                    r.y2()
                );

                let _ = tx.send(RenderMsg::Frame {
                    grid: grid_txt,
                    status,
                });

                last_render = Instant::now();
            }
        }

        let now = Instant::now();
        if now.duration_since(last_render).as_secs_f64() >= RENDER_INTERVAL {
            let elapsed = start.elapsed().as_secs_f64();
            let it_s = iter as f64 / elapsed.max(1e-9);

            let status = format!(
                "iter={} | best={} | {:.0} it/s | {:.1}s",
                iter, best_area, it_s, elapsed
            );
            let _ = tx.send(RenderMsg::Status { status });
            last_render = now;
        }
    }
}

fn render_loop(rx: mpsc::Receiver<RenderMsg>) {
    let mut out = io::stdout().lock();

    // Track whether we have an "active" status line so updates overwrite it.
    // We keep the status line as the most recent terminal line.
    loop {
        let msg = match rx.recv() {
            Ok(m) => m,
            Err(_) => break,
        };

        // Drain to keep only the latest (avoids lag)
        let mut latest = msg;
        for m in rx.try_iter() {
            latest = m;
        }

        match latest {
            RenderMsg::Frame { grid, status } => {
                // If we're currently sitting on a status line, start a fresh line before grid.
                // (So the grid doesn't overwrite the status line.)
                let _ = write!(out, "\r{CLEAR_LINE}\n");

                // Print grid as a block (ends with newline already or not; doesn't matter much)
                let _ = writeln!(out, "{grid}");

                // Print status line (no newline, so it can be rewritten)
                let _ = write!(out, "\r{CLEAR_LINE}{status}");
            }
            RenderMsg::Status { status } => {
                // Rewrite status line in-place (no newline)
                let _ = write!(out, "\r{CLEAR_LINE}{status}");
            }
        }

        let _ = out.flush();
    }
}
