use std::error::Error;
use std::path::{Path, PathBuf};
use std::env;
use lopdf::Document;

/// Detects whether a file needs OCR processing.
/// Returns true if OCR is needed (scanned document or image file), false otherwise.
pub fn needs_ocr(content: &[u8], file_path: &Path) -> Result<bool, Box<dyn Error>> {
    let extension = file_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase());

    let ext = match extension.as_deref() {
        Some(e) => e,
        None => return Ok(false),
    };

    // Image files always need OCR
    if matches!(ext, "jpg" | "jpeg" | "png" | "tiff" | "tif") {
        tracing::info!("Image file '{}' will be processed with OCR", file_path.display());
        return Ok(true);
    }

    // Only check PDFs for text layer
    if ext != "pdf" {
        return Ok(false);
    }

    // Try to load the PDF
    let document = match Document::load_mem(content) {
        Ok(doc) => doc,
        Err(e) => {
            tracing::warn!(
                "Failed to parse PDF '{}' for text detection: {}. Assuming OCR needed.",
                file_path.display(),
                e
            );
            // If we can't parse the PDF, assume it needs OCR
            return Ok(true);
        }
    };

    // Check if any page has text content
    let pages = match document.get_pages() {
        pages if pages.is_empty() => {
            tracing::debug!("PDF '{}' has no pages", file_path.display());
            return Ok(true);
        }
        pages => pages,
    };

    // Sample first few pages to check for text
    let pages_to_check = pages.len().min(3); // Check up to 3 pages
    let mut total_text_length = 0;

    for page_num in 1..=pages_to_check {
        if let Ok(text) = document.extract_text(&[page_num as u32]) {
            total_text_length += text.trim().len();
        }
    }

    // If we found very little or no text, assume it's a scanned document
    let needs_ocr = total_text_length < 50; // Threshold: less than 50 characters indicates scanned doc

    if needs_ocr {
        tracing::info!(
            "PDF '{}' appears to be scanned (found only {} chars in first {} pages). OCR will be applied.",
            file_path.display(),
            total_text_length,
            pages_to_check
        );
    } else {
        tracing::debug!(
            "PDF '{}' contains text layer ({} chars in first {} pages). Skipping OCR.",
            file_path.display(),
            total_text_length,
            pages_to_check
        );
    }

    Ok(needs_ocr)
}

/// OCR preprocessor using kreuzberg library.
pub struct OcrPreprocessor;

impl OcrPreprocessor {
    /// Processes a scanned document through OCR to extract text.
    ///
    /// # Arguments
    /// * `content` - The binary content of the file
    /// * `file_path` - Path to the file (used for logging and extension detection)
    ///
    /// # Returns
    /// Extracted text from the document, or an error if OCR fails
    pub fn process(content: &[u8], file_path: &Path) -> Result<String, Box<dyn Error>> {
        use std::fs;

        tracing::info!("Starting OCR processing for '{}'", file_path.display());

        // Create a temporary file for kreuzberg to process
        let temp_dir = std::env::temp_dir();
        let file_name = file_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let temp_file = temp_dir.join(format!("ocr_input_{}", file_name));

        // Write content to temp file
        fs::write(&temp_file, content).map_err(|e| {
            format!("Failed to write temporary OCR file: {}", e)
        })?;

        tracing::debug!("Temp file created: {}", temp_file.display());
        tracing::debug!("Temp file size: {} bytes", content.len());
        tracing::debug!("Original file: {}", file_path.display());

        // Clone for moving into thread
        let temp_file_clone = temp_file.clone();
        let file_path_display = file_path.display().to_string();

        // Run kreuzberg on a separate OS thread to avoid nested runtime issues
        // kreuzberg internally creates its own tokio runtime, so we must isolate it
        let result = std::thread::spawn(move || {
            #[cfg(unix)]
            {
                // Suppress Tesseract's "Estimating resolution" output by redirecting stderr
                use std::os::unix::io::AsRawFd;
                let stderr_fd = std::io::stderr().as_raw_fd();
                let saved_stderr = unsafe { libc::dup(stderr_fd) };

                // Redirect stderr to /dev/null
                let devnull = std::fs::OpenOptions::new()
                    .write(true)
                    .open("/dev/null")
                    .ok();

                if let Some(null_file) = devnull {
                    unsafe {
                        libc::dup2(null_file.as_raw_fd(), stderr_fd);
                    }
                }

                // Run OCR
                let result = Self::extract_with_kreuzberg(&temp_file_clone);

                // Restore original stderr
                if saved_stderr >= 0 {
                    unsafe {
                        libc::dup2(saved_stderr, stderr_fd);
                        libc::close(saved_stderr);
                    }
                }

                result
            }

            #[cfg(not(unix))]
            {
                // On non-Unix systems, run without suppression
                Self::extract_with_kreuzberg(&temp_file_clone)
            }
        })
        .join()
        .unwrap_or_else(|_| {
            Err(kreuzberg::KreuzbergError::UnsupportedFormat(
                "Thread panicked during OCR processing".to_string()
            ))
        });

        // Clean up temp file
        let _ = fs::remove_file(&temp_file);

        match result {
            Ok(extraction_result) => {
                let text = extraction_result.content;
                tracing::info!(
                    "OCR completed for '{}'. Extracted {} characters.",
                    file_path_display,
                    text.len()
                );

                if text.trim().is_empty() {
                    tracing::warn!(
                        "OCR completed but extracted no text from '{}'",
                        file_path_display
                    );
                }

                Ok(text)
            }
            Err(e) => {
                tracing::error!(
                    "OCR failed for '{}': {}",
                    file_path_display,
                    e
                );
                Err(format!("OCR processing failed: {}", e).into())
            }
        }
    }

    /// Find tessdata directory relative to current directory or binary location
    fn find_tessdata_dir() -> Option<PathBuf> {
        // Try multiple locations
        let candidates = vec![
            // 1. Relative to current working directory
            PathBuf::from("./support/tessdata"),
            PathBuf::from("../support/tessdata"),
            // 2. Relative to binary location
            env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.join("support/tessdata")))
                .unwrap_or_default(),
            // 3. Environment variable
            env::var("TESSDATA_PREFIX").ok().map(PathBuf::from).unwrap_or_default(),
        ];

        for candidate in candidates {
            if candidate.exists() && candidate.join("eng.traineddata").exists() {
                tracing::debug!("Found tessdata at: {}", candidate.display());
                return Some(candidate);
            }
        }

        tracing::error!("Tessdata directory not found. Searched: ./support/tessdata, ../support/tessdata, [binary_dir]/support/tessdata, $TESSDATA_PREFIX");
        None
    }

    /// Internal helper to call kreuzberg extraction
    fn extract_with_kreuzberg(temp_file: &Path) -> Result<kreuzberg::ExtractionResult, kreuzberg::KreuzbergError> {
        // Set TESSDATA_PREFIX if we can find tessdata directory
        if let Some(tessdata_dir) = Self::find_tessdata_dir() {
            env::set_var("TESSDATA_PREFIX", tessdata_dir);
        } else {
            tracing::error!("Cannot perform OCR without tessdata files. Run: ./scripts/download-tessdata.sh");
            return Err(kreuzberg::KreuzbergError::UnsupportedFormat(
                "Tessdata files not found. Run ./scripts/download-tessdata.sh to download them.".to_string()
            ));
        }

        // Configure OCR with Tesseract backend using default config
        let ocr_config = kreuzberg::OcrConfig {
            backend: "tesseract".to_string(),
            language: "eng".to_string(),
            ..Default::default()
        };

        let config = kreuzberg::ExtractionConfig {
            ocr: Some(ocr_config),
            force_ocr: true,  // Force OCR even if text is detected
            ..Default::default()
        };

        kreuzberg::extract_file_sync(
            temp_file,
            None, // No specific MIME type hint
            &config,
        )
    }

    /// Checks if kreuzberg is available for OCR processing.
    /// This is useful for conditional features.
    pub fn is_available() -> bool {
        // For now, we assume kreuzberg is always available if compiled in
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_needs_ocr_non_pdf() {
        let content = b"test content";
        let path = Path::new("test.txt");

        let result = needs_ocr(content, path).unwrap();
        assert!(!result, "Non-PDF files should not need OCR");
    }
}
