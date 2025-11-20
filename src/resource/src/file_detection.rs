use std::path::Path;
use std::sync::{Arc, Mutex, Once};
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct FileDetectionConfig {
    pub use_magika: bool,
    pub magika_fallback_to_regex: bool,
}

impl Default for FileDetectionConfig {
    fn default() -> Self {
        Self {
            use_magika: false, // Magika disabled due to ONNX Runtime mutex bug on macOS
            magika_fallback_to_regex: true,
        }
    }
}

// Global session with proper once-only initialization
static MAGIKA_SESSION_INIT: Once = Once::new();
static mut MAGIKA_SESSION: Option<Arc<Mutex<magika::Session>>> = None;

#[derive(Debug, Clone)]
pub struct FileTypeDetector {
    config: FileDetectionConfig,
}

impl FileTypeDetector {
    pub fn new(config: FileDetectionConfig) -> Self {
        Self { config }
    }

    pub fn detect_file_type(&self, file_path: &str) -> Result<Option<String>> {
        if self.config.use_magika {
            match self.detect_with_magika(file_path) {
                Ok(Some(file_type)) => return Ok(Some(file_type)),
                Ok(None) => {
                    if self.config.magika_fallback_to_regex {
                        return self.detect_with_extension(file_path);
                    }
                }
                Err(_) => {
                    if self.config.magika_fallback_to_regex {
                        return self.detect_with_extension(file_path);
                    }
                }
            }
        } else {
            return self.detect_with_extension(file_path);
        }
        
        Ok(None)
    }

    fn detect_with_magika(&self, file_path: &str) -> Result<Option<String>> {
        // Initialize the global session once
        unsafe {
            MAGIKA_SESSION_INIT.call_once(|| {
                if let Ok(session) = magika::Session::new() {
                    MAGIKA_SESSION = Some(Arc::new(Mutex::new(session)));
                }
            });
        }
        
        // Use the global session
        unsafe {
            if let Some(ref session_arc) = MAGIKA_SESSION {
                match session_arc.lock() {
                    Ok(mut session) => {
                        match session.identify_file_sync(file_path) {
                            Ok(result) => {
                                let file_type = result.info().label;
                                Ok(Some(Self::map_magika_type_to_nature(file_type)))
                            }
                            Err(_) => Ok(None), // Magika failed, fallback to extension detection
                        }
                    }
                    Err(_) => Ok(None), // Mutex lock failed, fallback to extension detection
                }
            } else {
                Ok(None) // Session initialization failed, fallback to extension detection
            }
        }
    }

    fn map_magika_type_to_nature(magika_type: &str) -> String {
        // Map Magika content type labels to surveilr nature strings
        match magika_type.to_lowercase().as_str() {
            "javascript" => "js".to_string(),
            "typescript" => "ts".to_string(),
            "python" => "py".to_string(),
            "shell" => "sh".to_string(),
            "batch" => "bat".to_string(),
            "powershell" => "ps1".to_string(),
            "ruby" => "rb".to_string(),
            "php" => "php".to_string(),
            "java" => "java".to_string(),
            "rust" => "rs".to_string(),
            "markdown" => "md".to_string(),
            "html" => "html".to_string(),
            "json" => "json".to_string(),
            "jsonlines" => "jsonl".to_string(),
            "xml" => "xml".to_string(),
            "yaml" => "yml".to_string(),
            "toml" => "toml".to_string(),
            "csv" => "csv".to_string(),
            "tsv" => "tsv".to_string(),
            "pdf" => "pdf".to_string(),
            "docx" => "docx".to_string(),
            "pptx" => "pptx".to_string(),
            "xlsx" => "xlsx".to_string(),
            "zip" => "zip".to_string(),
            "tar" => "tar".to_string(),
            "gzip" => "gz".to_string(),
            "jpeg" | "jpg" => "jpg".to_string(),
            "png" => "png".to_string(),
            "gif" => "gif".to_string(),
            "svg" => "svg".to_string(),
            "mp4" => "mp4".to_string(),
            "mp3" => "mp3".to_string(),
            "plaintext" | "text" => "txt".to_string(),
            _ => magika_type.to_lowercase(), // Use Magika type as-is for unknown mappings
        }
    }

    fn detect_with_extension(&self, file_path: &str) -> Result<Option<String>> {
        if let Some(extension) = Path::new(file_path)
            .extension()
            .and_then(|ext| ext.to_str())
        {
            Ok(Some(extension.to_lowercase()))
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extension_fallback() {
        let detector = FileTypeDetector::new(FileDetectionConfig {
            use_magika: false,
            magika_fallback_to_regex: true,
        });
        
        assert_eq!(
            detector.detect_file_type("test.txt").unwrap(),
            Some("txt".to_string())
        );
        assert_eq!(
            detector.detect_file_type("test.JSON").unwrap(),
            Some("json".to_string())
        );
        assert_eq!(
            detector.detect_file_type("no_extension").unwrap(),
            None
        );
    }
}