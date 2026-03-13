use crate::{db_types::Weights, html::HtmlBuilder};
use std::fmt::Write;

impl HtmlBuilder {
    pub fn weights_graph(mut self, weights: &[Weights]) -> Result<Self, std::fmt::Error> {
        let y_graph_size: f32 = 680.0;
        let x_graph_size: f32 = 1220.0;
        let x_graph_offset: f32 = 40.0;
        let y_graph_offset: f32 = 20.0;

        let mut max_weight = weights
            .iter()
            .map(|f| f.weight)
            .reduce(f32::max)
            .unwrap_or_default();
        let mut min_weight = weights
            .iter()
            .map(|f| f.weight)
            .reduce(f32::min)
            .unwrap_or_default();
        max_weight += 2.0;
        min_weight -= 2.0;

        let range = max_weight - min_weight;
        let sy = y_graph_size / range;
        let first_step = max_weight.floor() as i32;
        let last_step = min_weight.ceil() as i32;
        write!(
            &mut self,
            r#"<div class="interactive_graph" axis-x-name="Datum" axis-y-name="Gewicht">
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 720">
<defs>
    <linearGradient id="weight-gradient" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color="orange" stop-opacity="0.3" />
        <stop offset="100%" stop-color="orange" stop-opacity="0.05" />
    </linearGradient>
</defs>
"# //<line x1="40" y1="20" x2="40" y2="700" stroke="currentColor" stroke-width="2"/>
               //<line x1="40" y1="700" x2="1260" y2="700" stroke="currentColor" stroke-width="2"/>
        )?;

        let interval = (first_step - last_step + 9) / 10;

        for step in last_step..=first_step {
            if step % interval != 0 {
                continue;
            }

            let y = y_graph_offset + (max_weight - step as f32) * sy;
            let ty = y + 2.0;
            write!(
                &mut self,
                r#"<line x1="40" y1="{y}" x2="1260" y2="{y}" stroke-opacity="0.2" stroke-dasharray="4 3" stroke="currentColor" stroke-width="1"/>
<text x="35" y="{ty}" font-size="12" text-anchor="end" fill="currentColor">{step}Kg</text>"#
            )?;
        }

        let steps = weights.len() - 1;
        let sx = x_graph_size / steps as f32;

        for (i, point) in weights.iter().enumerate() {
            let y = y_graph_offset + (max_weight - point.weight) * sy;
            let x = x_graph_offset + sx * i as f32;
            write!(
                &mut self,
                r#"<circle cx="{x}" cy="{y}" r="4" fill="orange" />"#
            )?;
        }

        let crpoints: Vec<_> = weights
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let y = y_graph_offset + (max_weight - w.weight) * sy;
                let x = x_graph_offset + sx * i as f32;
                (x, y)
            })
            .collect();

        let path = catmull_rom_path(&crpoints);
        let last_x = x_graph_offset + x_graph_size;
        let first_x = x_graph_offset;
        let bottom = y_graph_offset + y_graph_size;
        write!(
            &mut self,
            r#"<path d="{path} L {last_x} {bottom} L {first_x} {bottom} Z"
fill="url(#weight-gradient)" />"#
        )?;
        write!(
            &mut self,
            r#"<path d="{path}"
    fill="none"
    stroke="orange"
    stroke-width="2" />"#
        )?;

        self.write_str("</svg></div>")?;
        Ok(self)
    }
}

fn catmull_rom_path(points: &[(f32, f32)]) -> String {
    if points.len() < 2 {
        return String::new();
    }

    let mut d = format!("M {} {}", points[0].0, points[0].1);

    for i in 0..points.len() - 1 {
        // 4 points — clamp to edges for first/last segments
        let p0 = points[i.saturating_sub(1)];
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = points[(i + 2).min(points.len() - 1)];

        // Control points
        let cp1x = p1.0 + (p2.0 - p0.0) / 6.0;
        let cp1y = p1.1 + (p2.1 - p0.1) / 6.0;
        let cp2x = p2.0 - (p3.0 - p1.0) / 6.0;
        let cp2y = p2.1 - (p3.1 - p1.1) / 6.0;

        d.push_str(&format!(
            " C {cp1x} {cp1y}, {cp2x} {cp2y}, {} {}",
            p2.0, p2.1
        ));
    }

    d
}
