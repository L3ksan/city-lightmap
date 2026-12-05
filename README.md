# city-lightmap

A prototype engine in Rust for modeling urban lighting grids, detecting under-lit ("dark") zones, and exporting SVG illumination heatmaps.

## Overview

`city-lightmap` provides a lightweight 2D spatial grid model for city lighting infrastructure:

- **Light Nodes**: Street lamps, plazas, traffic lights, and building facades with configurable coordinates, radius, intensity, and active/faulty state.
- **Falloff Model**: Smooth quadratic falloff per node with additive clamped blending across the district grid.
- **Coverage Analytics**: Calculates percentage of well-lit cells and counts under-lit cells below a configurable threshold.
- **SVG Heatmap Export**: Generates a self-contained SVG visualization showing illumination intensity and node statuses (active vs. faulty).

## Quick Start

Run the demo district simulation and generate `lightmap.svg`:

```bash
cargo run -- --out lightmap.svg --threshold 0.25
```

Run unit tests:

```bash
cargo test
```

## Planned Roadmap

- GeoJSON / OpenStreetMap street network import
- Time-of-day dimming schedules and energy consumption estimates
- Interactive web canvas viewer on top of exported grid data

## License

MIT
