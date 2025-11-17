use std::path::Path;
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct FileDetectionConfig {
    pub use_magika: bool,
    pub magika_fallback_to_regex: bool,
}

impl Default for FileDetectionConfig {
    fn default() -> Self {
        Self {
            use_magika: true,
            magika_fallback_to_regex: true,
        }
    }
}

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
        // TODO: Implement actual Magika integration
        // For now, return None to trigger fallback
        let _ = file_path; // Suppress unused parameter warning
        Ok(None)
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