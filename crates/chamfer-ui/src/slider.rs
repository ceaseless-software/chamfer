use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_slider
    }
}

pub struct Slider {
    pub id: String,
    pub name: String,
    pub label: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub value: f64,
    pub disabled: bool,
    pub root_class: Option<String>,
    pub track_class: Option<String>,
    pub range_class: Option<String>,
    pub thumb_class: Option<String>,
}

impl Renderable for Slider {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let clamped = self.value.clamp(self.min, self.max);
        let span = (self.max - self.min).max(f64::EPSILON);
        let pct = ((clamped - self.min) / span) * 100.0;
        let pct_style = format!("--slider-pct: {pct:.2}%;");
        let min_s = self.min.to_string();
        let max_s = self.max.to_string();
        let step_s = self.step.to_string();
        let val_s = clamped.to_string();
        rsx! {
            <ch-slider
                data-min=(min_s.as_str())
                data-max=(max_s.as_str())
                data-step=(step_s.as_str())
                data-value=(val_s.as_str())
                data-disabled=[self.disabled.then_some("")]
                style=(pct_style)
                class=(self.root_class.as_deref())
            >
                <div data-slider-track class=(self.track_class.as_deref())>
                    <div data-slider-range class=(self.range_class.as_deref())></div>
                </div>
                <span
                    role="slider"
                    id=(self.id.as_str())
                    tabindex=(if self.disabled { "-1" } else { "0" })
                    aria-label=(self.label.as_str())
                    aria-valuemin=(min_s.as_str())
                    aria-valuemax=(max_s.as_str())
                    aria-valuenow=(val_s.as_str())
                    aria-disabled=[self.disabled.then_some("true")]
                    data-slider-thumb
                    class=(self.thumb_class.as_deref())
                ></span>
                <input
                    type="hidden"
                    name=(self.name.as_str())
                    value=(val_s.as_str())
                    data-slider-input
                />
            </ch-slider>
        }
        .render_to(buffer);
    }
}
