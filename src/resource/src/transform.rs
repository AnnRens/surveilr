use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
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
    
    pub fn new_safe() -> Result<Self, Box<dyn Error>> {
        // Wrap MarkItDown::new() in panic handling in case it panics during initialization
        let result = std::panic::catch_unwind(|| {
            MarkItDown::new()
        });
        
        match result {
            Ok(markitdown) => Ok(Self { markitdown }),
            Err(_) => Err("Failed to initialize MarkItDown transformer due to panic".into()),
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
        
        // Create conversion options with file extension (normalized to lowercase)
        let options = file_path.extension().and_then(|s| s.to_str()).map(|ext| ConversionOptions {
            file_extension: Some(format!(".{}", ext.to_lowercase())),
            url: None,
            llm_client: None,
            llm_model: None,
        });
        
        // Install a temporary panic hook to suppress markitdown panic messages
        let original_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {
            // Suppress panic output during markitdown conversion
        }));
        
        // Wrap the markitdown conversion in comprehensive panic and error handling
        let convert_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<markitdown::model::DocumentConverterResult, Box<dyn Error>> {
            // Additional safety: check if temp file was written successfully before conversion
            if !temp_file.exists() {
                return Err("Failed to create temporary file for conversion".into());
            }
            
            // Attempt the conversion
            match self.markitdown.convert(&temp_file.to_string_lossy(), options) {
                Some(result) => Ok(result),
                None => Err("MarkItDown conversion returned None".into()),
            }
        }));
        
        // Restore the original panic hook
        std::panic::set_hook(original_hook);
        
        // Clean up temp file regardless of success/failure
        let _ = fs::remove_file(&temp_file);
        
        match convert_result {
            Ok(Ok(markdown)) => {
                Ok(markdown.text_content)
            },
            Ok(Err(e)) => {
                eprintln!("Warning: MarkItDown conversion error for '{}': {}", file_path.display(), e);
                Err(format!("MarkItDown conversion failed: {}", e).into())
            },
            Err(panic_info) => {
                // Extract panic message if possible for a single comprehensive log
                let panic_details = if let Some(panic_msg) = panic_info.downcast_ref::<String>() {
                    format!(" ({})", panic_msg)
                } else if let Some(panic_msg) = panic_info.downcast_ref::<&str>() {
                    format!(" ({})", panic_msg)
                } else {
                    String::new()
                };
                
                eprintln!("Warning: Corrupted file '{}' skipped due to conversion error{}", file_path.display(), panic_details);
                
                Err("File appears to be severely corrupted and caused a panic during processing".into())
            }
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
    let mut transformers: Vec<Box<dyn DocumentTransformer>> = Vec::new();
    
    // Try to create MarkItDown transformer safely
    match MarkItDownTransformer::new_safe() {
        Ok(transformer) => {
            transformers.push(Box::new(transformer));
        }
        Err(e) => {
            eprintln!("Warning: Failed to initialize MarkItDown transformer: {}", e);
            eprintln!("Document transformation will be unavailable for this session.");
        }
    }
    
    transformers
}