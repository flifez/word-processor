use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct WpdocBundle {
    pub path: PathBuf,
}

impl WpdocBundle {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn document_xml_path(&self) -> PathBuf {
        self.path.join("Document.xml")
    }

    pub fn styles_xml_path(&self) -> PathBuf {
        self.path.join("Styles.xml")
    }

    pub fn info_plist_path(&self) -> PathBuf {
        self.path.join("Info.plist")
    }

    pub fn assets_dir(&self) -> PathBuf {
        self.path.join("Assets")
    }

    pub fn images_dir(&self) -> PathBuf {
        self.path.join("Assets").join("Images")
    }
}
