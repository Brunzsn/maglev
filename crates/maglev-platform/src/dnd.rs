/// Payload of a file/system drag & drop interaction (SPEC §7.2 `drop`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropData {
    Files(Vec<String>),
    Text(String),
}

impl DropData {
    pub fn files(&self) -> &[String] {
        match self {
            Self::Files(paths) => paths,
            Self::Text(_) => &[],
        }
    }
}
