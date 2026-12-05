use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightCategory {
    StreetLamp,
    Plaza,
    Traffic,
    Building,
}

impl LightCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StreetLamp => "street_lamp",
            Self::Plaza => "plaza",
            Self::Traffic => "traffic",
            Self::Building => "building",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LightNode {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub intensity: f32,
    pub category: LightCategory,
    pub active: bool,
}

pub struct LightMap {
    pub width: usize,
    pub height: usize,
    nodes: Vec<LightNode>,
}

impl LightMap {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            nodes: Vec::new(),
        }
    }

    pub fn add_node(&mut self, node: LightNode) {
        self.nodes.push(node);
    }

    pub fn nodes(&self) -> &[LightNode] {
        &self.nodes
    }

    /// Computes normalized illumination values in [0.0, 1.0] for each grid cell.
    pub fn compute_grid(&self) -> Vec<f32> {
        let mut grid = vec![0.0f32; self.width * self.height];

        for node in self.nodes.iter().filter(|n| n.active && n.radius > 0.0) {
            let r_ceil = node.radius.ceil() as isize;
            let min_x = ((node.x as isize) - r_ceil).max(0) as usize;
            let max_x = ((node.x as isize) + r_ceil).min((self.width as isize) - 1) as usize;
            let min_y = ((node.y as isize) - r_ceil).max(0) as usize;
            let max_y = ((node.y as isize) + r_ceil).min((self.height as isize) - 1) as usize;

            let r_sq = node.radius * node.radius;

            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let dx = (x as f32) - node.x;
                    let dy = (y as f32) - node.y;
                    let dist_sq = dx * dx + dy * dy;
                    if dist_sq <= r_sq {
                        let falloff = 1.0 - (dist_sq / r_sq);
                        let contribution = node.intensity * falloff * falloff;
                        let idx = y * self.width + x;
                        grid[idx] = (grid[idx] + contribution).min(1.0);
                    }
                }
            }
        }

        grid
    }

    /// Returns the fraction of cells whose illumination meets or exceeds `threshold`.
    pub fn coverage_ratio(&self, grid: &[f32], threshold: f32) -> f32 {
        if grid.is_empty() {
            return 0.0;
        }
        let lit = grid.iter().filter(|&&v| v >= threshold).count();
        (lit as f32) / (grid.len() as f32)
    }

    /// Counts how many cells fall below `threshold` illumination.
    pub fn dark_cell_count(&self, grid: &[f32], threshold: f32) -> usize {
        grid.iter().filter(|&&v| v < threshold).count()
    }

    /// Renders a self-contained SVG heatmap of the urban lighting grid.
    pub fn render_svg(&self, grid: &[f32], cell_px: usize) -> String {
        let svg_w = self.width * cell_px;
        let svg_h = self.height * cell_px;
        let mut out = String::with_capacity(grid.len() * 48);

        let _ = writeln!(
            out,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{svg_w}\" height=\"{svg_h}\" viewBox=\"0 0 {svg_w} {svg_h}\">"
        );
        let _ = writeln!(
            out,
            "  <rect width=\"100%\" height=\"100%\" fill=\"#0b1020\"/>"
        );

        for y in 0..self.height {
            for x in 0..self.width {
                let val = grid[y * self.width + x].clamp(0.0, 1.0);
                if val < 0.03 {
                    continue;
                }
                let color = heat_color(val);
                let px = x * cell_px;
                let py = y * cell_px;
                let _ = writeln!(
                    out,
                    "  <rect x=\"{px}\" y=\"{py}\" width=\"{cell_px}\" height=\"{cell_px}\" fill=\"{color}\"/>"
                );
            }
        }

        for node in &self.nodes {
            let cx = (node.x * cell_px as f32) + (cell_px as f32) * 0.5;
            let cy = (node.y * cell_px as f32) + (cell_px as f32) * 0.5;
            let fill = if node.active { "#fff7cc" } else { "#ef4444" };
            let _ = writeln!(
                out,
                "  <circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"3\" fill=\"{fill}\" data-id=\"{}\" data-type=\"{}\"/>",
                node.id,
                node.category.as_str()
            );
        }

        out.push_str("</svg>\n");
        out
    }
}

fn heat_color(v: f32) -> String {
    let t = v.clamp(0.0, 1.0);
    let r = (24.0 + t * 231.0).round() as u8;
    let g = (32.0 + t * 188.0).round() as u8;
    let b = (68.0 + (1.0 - (t - 0.5).abs() * 2.0).max(0.0) * 60.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn build_demo_district() -> LightMap {
    let mut map = LightMap::new(64, 48);

    // Main avenue street lamps
    for (idx, x) in (6..=58).step_by(8).enumerate() {
        map.add_node(LightNode {
            id: format!("ave-{idx}"),
            x: x as f32,
            y: 22.0,
            radius: 9.0,
            intensity: 0.9,
            category: LightCategory::StreetLamp,
            active: true,
        });
    }

    // Central plaza cluster
    map.add_node(LightNode {
        id: "plaza-core".to_string(),
        x: 32.0,
        y: 24.0,
        radius: 14.0,
        intensity: 1.0,
        category: LightCategory::Plaza,
        active: true,
    });

    // Side street with one faulty lamp (active = false)
    for (idx, y) in [8.0, 16.0, 32.0, 40.0].into_iter().enumerate() {
        map.add_node(LightNode {
            id: format!("side-{idx}"),
            x: 16.0,
            y,
            radius: 7.5,
            intensity: 0.8,
            category: LightCategory::StreetLamp,
            active: idx != 2,
        });
    }

    // Building facade accent
    map.add_node(LightNode {
        id: "facade-east".to_string(),
        x: 50.0,
        y: 12.0,
        radius: 8.0,
        intensity: 0.75,
        category: LightCategory::Building,
        active: true,
    });

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_node_illuminates_center_and_decays() {
        let mut map = LightMap::new(21, 21);
        map.add_node(LightNode {
            id: "n1".to_string(),
            x: 10.0,
            y: 10.0,
            radius: 5.0,
            intensity: 1.0,
            category: LightCategory::StreetLamp,
            active: true,
        });

        let grid = map.compute_grid();
        let center = grid[10 * 21 + 10];
        let edge = grid[10 * 21 + 14];
        let outside = grid[0];

        assert!((center - 1.0).abs() < 1e-5);
        assert!(edge > 0.0 && edge < center);
        assert_eq!(outside, 0.0);
    }

    #[test]
    fn inactive_node_emits_no_light() {
        let mut map = LightMap::new(10, 10);
        map.add_node(LightNode {
            id: "off".to_string(),
            x: 5.0,
            y: 5.0,
            radius: 4.0,
            intensity: 1.0,
            category: LightCategory::StreetLamp,
            active: false,
        });

        let grid = map.compute_grid();
        assert_eq!(map.coverage_ratio(&grid, 0.1), 0.0);
        assert_eq!(map.dark_cell_count(&grid, 0.1), 100);
    }

    #[test]
    fn svg_render_contains_markers() {
        let map = build_demo_district();
        let grid = map.compute_grid();
        let svg = map.render_svg(&grid, 8);
        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("data-id=\"plaza-core\""));
    }
}
