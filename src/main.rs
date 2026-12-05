use std::env;
use std::fs;
use std::path::PathBuf;

use city_lightmap::build_demo_district;

fn main() {
    let mut out_path = PathBuf::from("lightmap.svg");
    let mut threshold = 0.25f32;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-o" | "--out" => {
                if let Some(val) = args.next() {
                    out_path = PathBuf::from(val);
                }
            }
            "-t" | "--threshold" => {
                if let Some(val) = args.next() {
                    if let Ok(parsed) = val.parse::<f32>() {
                        threshold = parsed.clamp(0.01, 1.0);
                    }
                }
            }
            "-h" | "--help" => {
                println!(
                    "city-lightmap - urban lighting grid prototype\n\nUSAGE:\n    city-lightmap [--out <SVG_PATH>] [--threshold <0.01..1.0>]"
                );
                return;
            }
            other => {
                eprintln!("Unknown argument: {other}");
                std::process::exit(1);
            }
        }
    }

    let map = build_demo_district();
    let grid = map.compute_grid();
    let coverage = map.coverage_ratio(&grid, threshold) * 100.0;
    let dark_cells = map.dark_cell_count(&grid, threshold);
    let svg = map.render_svg(&grid, 12);

    if let Err(err) = fs::write(&out_path, svg) {
        eprintln!("Failed to write {}: {err}", out_path.display());
        std::process::exit(1);
    }

    println!("District grid: {}x{}", map.width, map.height);
    println!("Light nodes:   {}", map.nodes().len());
    println!("Coverage (>={threshold:.2}): {coverage:.1}%");
    println!("Dark cells:    {dark_cells}");
    println!("Saved SVG to   {}", out_path.display());
}
