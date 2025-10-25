use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
use std::fs::OpenOptions;
use serde_json::Value as JsonValue;
use markitdown::{MarkItDown, model::ConversionOptions};
use regex::Regex;
use image;
use crate::{DEFAULT_MARKITDOWN_TRANSFORM_REGEX_PATTERNS, DEFAULT_METADATA_EXTRACT_REGEX_PATTERNS};

fn matches_transform_patterns(file_path: &Path) -> bool {
    let file_path_str = file_path.to_string_lossy();
    DEFAULT_MARKITDOWN_TRANSFORM_REGEX_PATTERNS.iter().any(|pattern| {
        Regex::new(pattern).is_ok_and(|regex| regex.is_match(&file_path_str))
    })
}

fn matches_metadata_patterns(file_path: &Path) -> bool {
    let file_path_str = file_path.to_string_lossy();
    DEFAULT_METADATA_EXTRACT_REGEX_PATTERNS.iter().any(|pattern| {
        Regex::new(pattern).is_ok_and(|regex| regex.is_match(&file_path_str))
    })
}

pub trait DocumentTransformer {
    fn can_transform(&self, file_path: &Path) -> bool;
    fn transform_to_markdown(&self, content: &[u8], file_path: &Path) -> Result<String, Box<dyn Error>>;
}

pub trait MetadataExtractor {
    fn can_extract(&self, file_path: &Path) -> bool;
    fn extract_metadata(&self, content: &[u8], file_path: &Path) -> Result<HashMap<String, JsonValue>, Box<dyn Error>>;
}

pub struct PdfMetadataExtractor;

impl MetadataExtractor for PdfMetadataExtractor {
    fn can_extract(&self, file_path: &Path) -> bool {
        matches_metadata_patterns(file_path) && 
        matches_transform_patterns(file_path) // PDF files that can be transformed also have metadata
    }

    fn extract_metadata(&self, content: &[u8], _file_path: &Path) -> Result<HashMap<String, JsonValue>, Box<dyn Error>> {
        let document = lopdf::Document::load_mem(content)?;
        let mut metadata = HashMap::new();

        if let Ok(trailer) = document.trailer.get(b"Info") {
            if let Ok(info_dict) = document.get_dictionary(trailer.as_reference()?) {
                for (key, value) in info_dict.iter() {
                    let key_str = String::from_utf8_lossy(key);
                    match value {
                        lopdf::Object::String(s, _) => {
                            let value_str = String::from_utf8_lossy(s);
                            metadata.insert(key_str.to_string(), JsonValue::String(value_str.to_string()));
                        }
                        lopdf::Object::Name(n) => {
                            metadata.insert(key_str.to_string(), JsonValue::String(String::from_utf8_lossy(n).to_string()));
                        }
                        _ => {
                            metadata.insert(key_str.to_string(), JsonValue::String(format!("{value:?}")));
                        }
                    }
                }
            }
        }

        if let Ok(version) = document.version.parse::<f32>() {
            metadata.insert("pdf_version".to_string(), JsonValue::Number(serde_json::Number::from_f64(version as f64).unwrap()));
        }

        metadata.insert("page_count".to_string(), JsonValue::Number(serde_json::Number::from(document.get_pages().len())));

        Ok(metadata)
    }
}

pub struct MarkItDownTransformer {
    markitdown: MarkItDown,
}

impl MarkItDownTransformer {
    pub fn new() -> Self {
        Self {
            markitdown: MarkItDown::new(),
        }
    }
}

impl Default for MarkItDownTransformer {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentTransformer for MarkItDownTransformer {
    fn can_transform(&self, file_path: &Path) -> bool {
        matches_transform_patterns(file_path)
    }

    fn transform_to_markdown(&self, content: &[u8], file_path: &Path) -> Result<String, Box<dyn Error>> {
        // Write content to a temporary file since markitdown works with file paths
        use std::fs;
        
        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join(format!("markitdown_input_{}", file_path.file_name().unwrap_or_default().to_string_lossy()));
        
        // Write the content to temp file
        fs::write(&temp_file, content)?;
        
        // Create conversion options with file extension
        let options = file_path.extension().and_then(|s| s.to_str()).map(|ext| ConversionOptions {
            file_extension: Some(format!(".{ext}")),
            url: None,
            llm_client: None,
            llm_model: None,
        });
        
        // Suppress stdout/stderr during markitdown conversion to prevent debug output
        let result = {
            // Open /dev/null (Unix) or NUL (Windows) to redirect output
            #[cfg(unix)]
            let null_file = OpenOptions::new().write(true).open("/dev/null")?;
            #[cfg(windows)]
            let null_file = OpenOptions::new().write(true).open("NUL")?;
            
            // Save original stdout/stderr
            let stdout_fd = unsafe { libc::dup(libc::STDOUT_FILENO) };
            let stderr_fd = unsafe { libc::dup(libc::STDERR_FILENO) };
            
            // Redirect stdout/stderr to null
            #[cfg(unix)]
            {
                use std::os::unix::io::AsRawFd;
                unsafe {
                    libc::dup2(null_file.as_raw_fd(), libc::STDOUT_FILENO);
                    libc::dup2(null_file.as_raw_fd(), libc::STDERR_FILENO);
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::io::AsRawHandle;
                // Windows redirection would be more complex, fallback to normal execution
            }
            
            // Call markitdown
            let result = self.markitdown.convert(&temp_file.to_string_lossy(), options);
            
            // Restore original stdout/stderr
            unsafe {
                libc::dup2(stdout_fd, libc::STDOUT_FILENO);
                libc::dup2(stderr_fd, libc::STDERR_FILENO);
                libc::close(stdout_fd);
                libc::close(stderr_fd);
            }
            
            result
        };
        
        // Clean up temp file
        let _ = fs::remove_file(&temp_file);
        
        match result {
            Some(markdown) => Ok(markdown.text_content),
            None => Err("MarkItDown conversion failed or unsupported file type".into()),
        }
    }
}


pub struct ImageMetadataExtractor;

impl MetadataExtractor for ImageMetadataExtractor {
    fn can_extract(&self, file_path: &Path) -> bool {
        matches_metadata_patterns(file_path) && 
        !matches_transform_patterns(file_path) // Images have metadata but no transformation
    }

    fn extract_metadata(&self, content: &[u8], file_path: &Path) -> Result<HashMap<String, JsonValue>, Box<dyn Error>> {
        let mut metadata = HashMap::new();
        
        metadata.insert("file_size".to_string(), JsonValue::Number(serde_json::Number::from(content.len())));
        
        // Get format from file extension
        if let Some(ext) = file_path.extension().and_then(|s| s.to_str()) {
            let format = ext.to_lowercase();
            metadata.insert("format".to_string(), JsonValue::String(format.clone()));
            metadata.insert("detected_format".to_string(), JsonValue::String(format.to_uppercase()));
        }

        // Use image library to extract dimensions and verify format
        match image::load_from_memory(content) {
            Ok(img) => {
                metadata.insert("width".to_string(), JsonValue::Number(serde_json::Number::from(img.width())));
                metadata.insert("height".to_string(), JsonValue::Number(serde_json::Number::from(img.height())));
                
                // The image library validates the format, so we know it's correct
                metadata.insert("is_valid_image".to_string(), JsonValue::Bool(true));
            }
            Err(_) => {
                metadata.insert("is_valid_image".to_string(), JsonValue::Bool(false));
            }
        }

        Ok(metadata)
    }
}


pub fn get_metadata_extractors() -> Vec<Box<dyn MetadataExtractor>> {
    vec![
        Box::new(PdfMetadataExtractor),
        Box::new(ImageMetadataExtractor),
    ]
}

pub fn get_document_transformers() -> Vec<Box<dyn DocumentTransformer>> {
    vec![
        Box::new(MarkItDownTransformer::new()),
    ]
}