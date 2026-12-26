use crate::styles::page as s;
use hypertext::{prelude::*, Raw};

fn theme_svg(svg: &str) -> String {
    svg.replace(
        r##"fill="#ffffff" font-size="##,
        r#"fill="var(--site-warm-fg)" font-size="#,
    )
    .replace("#f8f8f6", "var(--site-bg)")
    .replace("#ffffff", "var(--site-surface)")
    .replace("#13161b", "var(--site-ink)")
    .replace("#414954", "var(--site-ink-2)")
    .replace("#5b6472", "var(--site-ink-3)")
    .replace("#1e4d6b", "var(--site-accent)")
    .replace("#b8431e", "var(--site-warm)")
}

fn render_responsive_diagram(
    desktop_svg: &'static str,
    mobile_svg: &'static str,
    caption: &'static str,
) -> impl Renderable {
    let desktop = theme_svg(desktop_svg);
    let mobile = theme_svg(mobile_svg);
    rsx! {
        <figure class=(s::DIAGRAM_FIGURE)>
            <div class=(s::DIAGRAM_DESKTOP)>
                (Raw::dangerously_create(desktop.as_str()))
            </div>
            <div class=(s::DIAGRAM_MOBILE)>
                (Raw::dangerously_create(mobile.as_str()))
            </div>
            <figcaption class=(s::DIAGRAM_CAPTION)>(caption)</figcaption>
        </figure>
    }
}

pub struct SilosVsComponentsDiagram;

impl Renderable for SilosVsComponentsDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_responsive_diagram(
            include_str!("../../static/diagrams/silos-vs-components.svg"),
            include_str!("../../static/diagrams/silos-vs-components-mobile.svg"),
            "Traditional templates scatter one feature across three global silos. Chamfer groups markup, scoped CSS, and Light-DOM JS by component so deleting one folder cleanly removes all three.",
        )
        .render_to(buffer);
    }
}

pub struct SsrSequenceDiagram;

impl Renderable for SsrSequenceDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_responsive_diagram(
            include_str!("../../static/diagrams/ssr-sequence.svg"),
            include_str!("../../static/diagrams/ssr-sequence-mobile.svg"),
            "Client SPAs wait on JS + JSON before painting; SSR-bolted SPAs ship data twice and freeze clicks during hydration; Chamfer + Rust SSR returns final HTML once and is interactive immediately.",
        )
        .render_to(buffer);
    }
}

pub struct BuildPipelineDiagram;

impl Renderable for BuildPipelineDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_responsive_diagram(
            include_str!("../../static/diagrams/build-pipeline.svg"),
            include_str!("../../static/diagrams/build-pipeline-mobile.svg"),
            "Cargo runs Chamfer at build time to compile tokens, CSS modules, and Light-DOM scripts into typed Rust constants and hashed assets—rejecting rule violations before code ships.",
        )
        .render_to(buffer);
    }
}

pub struct StackQuadrantDiagram;

impl Renderable for StackQuadrantDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_responsive_diagram(
            include_str!("../../static/diagrams/stack-quadrant.svg"),
            include_str!("../../static/diagrams/stack-quadrant-mobile.svg"),
            "Positioning by rendering location (server vs client) and code organization (global vs component). Thick client apps belong in the bottom-right; fast SSR/SEO content sites belong in the top-right.",
        )
        .render_to(buffer);
    }
}
