use tufa::export::egui::{Grid, Ui};

use crate::crystallography::Block;

pub struct OwnedMetadata {
    name: String,
    title: Option<String>,  // struct.title
    method: Option<String>, // exptl.method
    date: Option<String>,   // diffrn_detector.pdbx_collection_date
    doi: Option<String>,    // _citation.pdbx_database_id_DOI
}

impl OwnedMetadata {
    pub fn new(block: &Block<'_>) -> Self {
        let get = |key| block.properties.get(key).map(|v| v.clone().into_owned());

        Self {
            name: block.name.to_owned(),
            title: get("struct.title"),
            method: get("exptl.method"),
            date: get("diffrn_detector.pdbx_collection_date"),
            doi: get("citation.pdbx_database_id_DOI"),
        }
    }

    pub fn ui(&self, ui: &mut Ui) {
        ui.heading(&self.name);
        if let Some(title) = &self.title {
            ui.label(title);
            ui.add_space(8.0);
        }

        Grid::new("crystallography_meta")
            .striped(true)
            .num_columns(2)
            .show(ui, |ui| {
                for (title, value) in [("Method", &self.method), ("Date", &self.date)] {
                    if let Some(value) = value {
                        ui.label(title);
                        ui.horizontal(|ui| {
                            ui.label(value);
                            ui.add_space(ui.available_width());
                        });
                        ui.end_row();
                    }
                }

                if let Some(doi) = &self.doi {
                    ui.label("Publication");
                    ui.hyperlink_to(doi, format!("https://www.doi.org/{doi}"));
                    ui.end_row();
                }
            });
    }
}
