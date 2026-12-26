use hypertext::prelude::*;

pub struct Progress {
    pub label: String,
    pub value: Option<f64>,
    pub max: f64,
    pub root_class: Option<String>,
    pub indicator_class: Option<String>,
}

impl Renderable for Progress {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let max = if self.max > 0.0 { self.max } else { 100.0 };
        let max_str = format!("{max}");
        let state = if self.value.is_some() {
            "determinate"
        } else {
            "indeterminate"
        };
        let clamped = self.value.map(|v| v.clamp(0.0, max));
        let now_str = clamped.map(|v| format!("{v}"));
        let pct_style = clamped.map(|v| format!("--progress-pct: {:.2}%", (v / max) * 100.0));
        rsx! {
            <div
                role="progressbar"
                aria-label=(self.label.as_str())
                aria-valuemin="0"
                aria-valuemax=(max_str)
                aria-valuenow=(now_str.as_deref())
                data-progress
                data-state=(state)
                style=(pct_style.as_deref())
                class=(self.root_class.as_deref())
            >
                <div
                    data-progress-indicator
                    data-state=(state)
                    class=(self.indicator_class.as_deref())
                ></div>
            </div>
        }
        .render_to(buffer);
    }
}
