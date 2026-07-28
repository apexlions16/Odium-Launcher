use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum FileOperation {
    Copy {
        source: String,
        target: String,
        sha256: String,
    },
    Replace {
        source: String,
        target: String,
        sha256: String,
    },
    DeleteCreatedFile {
        target: String,
    },
    BinaryPatch {
        source: String,
        target: String,
        sha256: String,
    },
    Extract {
        source: String,
        target: String,
        max_extracted_bytes: u64,
        max_file_count: u32,
    },
    MergeSupportedFormat {
        source: String,
        target: String,
        format: MergeFormat,
    },
    CreateDirectory {
        target: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MergeFormat {
    Json,
    Ini,
}
