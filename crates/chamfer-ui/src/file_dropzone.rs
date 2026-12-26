use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_file_dropzone
    }
}

pub struct FileDropzone {
    pub id: String,
    pub name: String,
    pub label: String,
    pub hint: Option<String>,
    pub accept: Option<String>,
    pub multiple: bool,
    pub max_bytes: Option<u64>,
    pub root_class: Option<String>,
    pub zone_class: Option<String>,
    pub input_class: Option<String>,
    pub list_class: Option<String>,
    pub error_class: Option<String>,
    pub clear_class: Option<String>,
}

impl Renderable for FileDropzone {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let max_bytes_attr = self.max_bytes.map(|b| b.to_string());
        rsx! {
            <ch-file-dropzone
                data-max-bytes=(max_bytes_attr.as_deref())
                class=(self.root_class.as_deref())
            >
                <label
                    for=(self.id.as_str())
                    data-dropzone-area
                    class=(self.zone_class.as_deref())
                >
                    <span>(self.label.as_str())</span>
                    @if let Some(hint) = self.hint.as_deref() {
                        <small>(hint)</small>
                    }
                    <input
                        type="file"
                        id=(self.id.as_str())
                        name=(self.name.as_str())
                        accept=(self.accept.as_deref())
                        multiple[self.multiple]
                        data-dropzone-input
                        class=(self.input_class.as_deref())
                    />
                </label>
                <ul data-dropzone-list hidden class=(self.list_class.as_deref())></ul>
                <p data-dropzone-error role="alert" hidden class=(self.error_class.as_deref())></p>
                <button type="button" data-dropzone-clear hidden class=(self.clear_class.as_deref())>
                    "Clear"
                </button>
            </ch-file-dropzone>
        }
        .render_to(buffer);
    }
}
