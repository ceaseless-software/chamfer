use hypertext::{define_elements, prelude::*, Raw, Rendered};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_data_table
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

impl SortDir {
    pub fn as_aria(self) -> &'static str {
        match self {
            Self::Asc => "ascending",
            Self::Desc => "descending",
        }
    }

    pub fn as_param(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub sortable: bool,
    pub sort_href: Option<String>,
    pub sort_dir: Option<SortDir>,
    pub header_class: Option<String>,
    pub sort_link_class: Option<String>,
}

pub struct TableRow {
    pub id: String,
    pub cells: Vec<Rendered<String>>,
    pub selected: bool,
    pub row_class: Option<String>,
}

pub struct DataTable<B: Renderable> {
    pub id: String,
    pub caption: String,
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
    pub selectable: bool,
    pub sticky_header: bool,
    pub empty_text: String,
    pub selection_input_name: String,
    pub root_class: Option<String>,
    pub bulk_bar_class: Option<String>,
    pub wrap_class: Option<String>,
    pub table_class: Option<String>,
    pub thead_class: Option<String>,
    pub th_class: Option<String>,
    pub tr_class: Option<String>,
    pub td_class: Option<String>,
    pub empty_class: Option<String>,
    pub checkbox_class: Option<String>,
    pub bulk_actions: B,
}

impl<B: Renderable> Renderable for DataTable<B> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let col_span = self.columns.len() + usize::from(self.selectable);
        rsx! {
            <ch-data-table
                id=(self.id.as_str())
                data-sticky-header=[self.sticky_header.then_some("")]
                class=(self.root_class.as_deref())
            >
                @if self.selectable {
                    <div
                        data-bulk-bar
                        hidden
                        role="region"
                        aria-label="Bulk actions"
                        class=(self.bulk_bar_class.as_deref())
                    >
                        <span data-selected-count aria-live="polite">"0 selected"</span>
                        (&self.bulk_actions)
                        <button type="button" data-table-clear-selection>"Clear"</button>
                    </div>
                }
                <div class=(self.wrap_class.as_deref())>
                    <table class=(self.table_class.as_deref())>
                        <caption>(self.caption.as_str())</caption>
                        <thead class=(self.thead_class.as_deref())>
                            <tr>
                                @if self.selectable {
                                    <th scope="col" class=(self.th_class.as_deref())>
                                        <input
                                            type="checkbox"
                                            data-table-select-all
                                            aria-label="Select all rows"
                                            class=(self.checkbox_class.as_deref())
                                        />
                                    </th>
                                }
                                @for col in &self.columns {
                                    @let aria_sort = col.sort_dir.map(SortDir::as_aria).or_else(|| col.sortable.then_some("none"));
                                    @let th_cls = col.header_class.as_deref().or(self.th_class.as_deref());
                                    <th
                                        scope="col"
                                        data-col-key=(col.key.as_str())
                                        aria-sort=(aria_sort)
                                        class=(th_cls)
                                    >
                                        @if col.sortable {
                                            @if let Some(href) = col.sort_href.as_deref() {
                                                <a href=(href) class=(col.sort_link_class.as_deref())>
                                                    (col.label.as_str())
                                                </a>
                                            } @else {
                                                (col.label.as_str())
                                            }
                                        } @else {
                                            (col.label.as_str())
                                        }
                                    </th>
                                }
                            </tr>
                        </thead>
                        <tbody data-table-body>
                            @if self.rows.is_empty() {
                                <tr>
                                    <td colspan=(col_span) class=(self.empty_class.as_deref())>
                                        (self.empty_text.as_str())
                                    </td>
                                </tr>
                            } @else {
                                @for row in &self.rows {
                                    @let tr_cls = row.row_class.as_deref().or(self.tr_class.as_deref());
                                    <tr
                                        data-row-id=(row.id.as_str())
                                        aria-selected=[self.selectable.then_some(if row.selected { "true" } else { "false" })]
                                        data-selected=[row.selected.then_some("")]
                                        class=(tr_cls)
                                    >
                                        @if self.selectable {
                                            <td class=(self.td_class.as_deref())>
                                                <input
                                                    type="checkbox"
                                                    name=(self.selection_input_name.as_str())
                                                    value=(row.id.as_str())
                                                    checked[row.selected]
                                                    data-table-row-select
                                                    aria-label=(format!("Select row {}", row.id))
                                                    class=(self.checkbox_class.as_deref())
                                                />
                                            </td>
                                        }
                                        @for cell in &row.cells {
                                            <td class=(self.td_class.as_deref())>
                                                (Raw::dangerously_create(cell.as_inner()))
                                            </td>
                                        }
                                    </tr>
                                }
                            }
                        </tbody>
                    </table>
                </div>
            </ch-data-table>
        }
        .render_to(buffer);
    }
}
