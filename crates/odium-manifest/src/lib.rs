use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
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

#[cfg(test)]
mod tests {
    use super::FileOperation;

    #[test]
    fn extract_operation_accepts_schema_camel_case_fields() {
        let json = r#"{
            "type": "extract",
            "source": "packages/audio.zst",
            "target": "staging/audio",
            "maxExtractedBytes": 1048576,
            "maxFileCount": 128
        }"#;

        let operation = serde_json::from_str::<FileOperation>(json);

        assert!(matches!(
            operation,
            Ok(FileOperation::Extract {
                max_extracted_bytes: 1_048_576,
                max_file_count: 128,
                ..
            })
        ));
    }

    #[test]
    fn extract_operation_rejects_missing_safety_limits() {
        let json = r#"{
            "type": "extract",
            "source": "packages/audio.zst",
            "target": "staging/audio"
        }"#;

        assert!(serde_json::from_str::<FileOperation>(json).is_err());
    }
}
