use crate::styles::page as s;
use hypertext::{prelude::*, Raw};

fn render_diagram(svg: &'static str, caption: &'static str) -> impl Renderable {
    rsx! {
        <figure class=(s::DIAGRAM_FIGURE)>
            <div class=(s::DIAGRAM_SCROLL)>
                (Raw::dangerously_create(svg))
            </div>
            <figcaption class=(s::DIAGRAM_CAPTION)>(caption)</figcaption>
        </figure>
    }
}

pub struct SilosVsComponentsDiagram;

impl Renderable for SilosVsComponentsDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_diagram(
            include_str!("../../static/diagrams/silos-vs-components.svg"),
            "Traditional templates scatter one feature across three global silos. css-kit groups markup, scoped CSS, and Light-DOM JS by component so deleting one folder cleanly removes all three.",
        )
        .render_to(buffer);
    }
}

pub struct SsrSequenceDiagram;

impl Renderable for SsrSequenceDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_diagram(
            include_str!("../../static/diagrams/ssr-sequence.svg"),
            "JS SSR frameworks send HTML plus duplicate JSON, fetch a 150–300 KB bundle, and hydrate the DOM a second time. Rust SSR with css-kit returns final HTML once with zero hydration.",
        )
        .render_to(buffer);
    }
}

pub struct BuildPipelineDiagram;

impl Renderable for BuildPipelineDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_diagram(
            include_str!("../../static/diagrams/build-pipeline.svg"),
            "Cargo runs css-kit at build time to compile tokens, CSS modules, and Light-DOM scripts into typed Rust constants and hashed assets—rejecting rule violations before code ships.",
        )
        .render_to(buffer);
    }
}

pub struct StackQuadrantDiagram;

impl Renderable for StackQuadrantDiagram {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        render_diagram(
            include_str!("../../static/diagrams/stack-quadrant.svg"),
            "Positioning by rendering location (server vs client) and code organization (global vs component). Thick client apps belong in the bottom-right; fast SSR/SEO content sites belong in the top-right.",
        )
        .render_to(buffer);
    }
}
