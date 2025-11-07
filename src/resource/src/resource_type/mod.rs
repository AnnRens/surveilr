use anyhow::anyhow;
use chrono::{DateTime, Utc};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::path::Path;
use serde_json::Value as JsonValue;

use crate::{BinaryContentSupplier, ContentResourceFlags, TextContentSupplier};
use crate::transform::{get_document_transformers, get_metadata_extractors};

use self::capexec::CapturableExecutable;

pub mod capexec;
pub struct ContentResource {
    pub flags: ContentResourceFlags,
    pub uri: String,
    pub nature: Option<String>,
    pub size: Option<u64>,
    pub created_at: Option<DateTime<Utc>>,
    pub last_modified_at: Option<DateTime<Utc>>,
    pub content_binary_supplier: Option<BinaryContentSupplier>,
    pub content_text_supplier: Option<TextContentSupplier>,
}

impl ContentResource {
    /// Extract metadata from the resource if CONTENT_ACQUIRABLE_METADATA flag is set
    pub fn extract_metadata(&self) -> Result<Option<HashMap<String, JsonValue>>, anyhow::Error> {
        if !self.flags.contains(ContentResourceFlags::CONTENT_ACQUIRABLE_METADATA) {
            return Ok(None);
        }
        if let Some(binary_supplier) = &self.content_binary_supplier {
            let binary_content = binary_supplier().map_err(|e| anyhow!("Failed to get binary content: {}", e))?;
            let content_bytes = binary_content.content_binary();
            let file_path = Path::new(&self.uri);
            let extractors = get_metadata_extractors();
            for extractor in extractors {
                if extractor.can_extract(file_path) {
                    match extractor.extract_metadata(content_bytes, file_path) {
                        Ok(metadata) => return Ok(Some(metadata)),
                        Err(_e) => {
                            // Error extracting metadata, continue trying other extractors
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Transform resource to markdown if CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN flag is set
    pub fn transform_to_markdown(&self) -> Result<Option<String>, anyhow::Error> {
        if !self.flags.contains(ContentResourceFlags::CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN) {
            return Ok(None);
        }
        if let Some(binary_supplier) = &self.content_binary_supplier {
            let binary_content = binary_supplier().map_err(|e| anyhow!("Failed to get binary content: {}", e))?;
            let content_bytes = binary_content.content_binary();
            let file_path = Path::new(&self.uri);
            
            let transformers = get_document_transformers();
            let mut last_error: Option<anyhow::Error> = None;
            for transformer in transformers {
                if transformer.can_transform(file_path) {
                    match transformer.transform_to_markdown(content_bytes, file_path) {
                        Ok(markdown) => return Ok(Some(markdown)),
                        Err(e) => {
                            // Log the specific error for debugging and continue trying other transformers
                            eprintln!("Failed to transform {} to markdown: {}", file_path.display(), e);
                            last_error = Some(anyhow!("Transformation failed: {}", e));
                        }
                    }
                }
            }
            
            // If we had transformation errors but no successful transformations, log the issue
            if let Some(err) = last_error {
                eprintln!("All markdown transformers failed for {}: {}", file_path.display(), err);
            }
        }

        Ok(None)
    }
}

pub struct CapturableExecResource<Resource> {
    pub resource: Resource,
    pub executable: CapturableExecutable,
}

pub struct PlainTextResource<Resource> {
    pub resource: Resource,
}

pub struct HtmlResource<Resource> {
    pub resource: Resource,
}

pub struct ImageResource<Resource> {
    pub resource: Resource,
}

pub enum JsonFormat {
    Json,
    JsonWithComments,
    Unknown,
}

pub struct JsonResource<Resource> {
    pub resource: Resource,
    pub format: JsonFormat,
}

pub enum JsonableTextSchema {
    TestAnythingProtocol,
    Toml,
    Yaml,
    Unknown,
}

pub struct JsonableTextResource<Resource> {
    pub resource: Resource,
    pub schema: JsonableTextSchema,
}

pub struct MarkdownResource<Resource> {
    pub resource: Resource,
}

pub enum SourceCodeInterpreter {
    TypeScript,
    JavaScript,
    Rust,
    PlantUml,
    Batch,
    Shell,
    Ruby,
    Python,
    PowerShell,
    Php,
    Java,
    Unknown,
}

pub struct SourceCodeResource<Resource> {
    pub resource: Resource,
    pub interpreter: SourceCodeInterpreter,
}

pub enum XmlSchema {
    Svg,
    Unknown,
}

pub struct XmlResource<Resource> {
    pub resource: Resource,
    pub schema: XmlSchema,
}

impl XmlResource<ContentResource> {
    pub fn transform_to_json(&self) -> Result<(String, String), anyhow::Error> {
        if let Some(text_supplier) = &self.resource.content_text_supplier {
            let text = text_supplier().map_err(|err| anyhow!("{}", err.to_string()))?;
            let src = text.content_text();
            let value: serde_json::Value =
                xmltojson::to_json(src).map_err(|_| anyhow!("Failed to convert JSON to XML"))?;
            let json = serde_json::to_string_pretty(&value)?;

            let hash = {
                let mut hasher = Sha1::new();
                hasher.update(&json);
                format!("{:x}", hasher.finalize())
            };

            Ok((json, hash))
        } else {
            Err(anyhow!(
                "Content supplier absent for: {}",
                self.resource.uri
            ))
        }
    }
}

pub enum XSV {
    Csv,
    Tsv,
    /// Space separated values
    Ssv,
    /// Pipe separated values
    Psv,
    Unknown,
}

pub struct XSVResource<Resource> {
    pub resource: Resource,
    pub delimeter: XSV,
}

impl From<String> for XSV {
    fn from(value: String) -> Self {
        match value.as_str() {
            "csv" => XSV::Csv,
            "tsv" => XSV::Tsv,
            "psv" => XSV::Psv,
            "ssv" => XSV::Ssv,
            _ => XSV::Unknown,
        }
    }
}

pub struct OfficeFileResource<Resource> {
    pub resource: Resource,
    pub file_type: OfficeFileType,
}

pub enum OfficeFileType {
    Pdf,
    Xls,
    Xlsx,
    Ods,
    Docx,
    Doc,
    Ppt,
    Pptx,
    Unknown,
}

impl From<String> for OfficeFileType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "pdf" => OfficeFileType::Pdf,
            "xls" => OfficeFileType::Xls,
            "xlsx" => OfficeFileType::Xlsx,
            "ods" => OfficeFileType::Ods,
            "docx" => OfficeFileType::Docx,
            "doc" => OfficeFileType::Doc,
            "ppt" => OfficeFileType::Ppt,
            "pptx" => OfficeFileType::Pptx,
            _ => OfficeFileType::Unknown,
        }
    }
}

pub struct ArchiveResource<Resource> {
    pub resource: Resource,
    pub archive_type: ArchiveType,
}

pub enum ArchiveType {
    Zip,
    Tar,
    TarGz,
    TarZst,
    Unknown,
}

impl From<String> for ArchiveType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "zip" => ArchiveType::Zip,
            "tar" => ArchiveType::Tar,
            "gz" if value.ends_with(".tar.gz") => ArchiveType::TarGz,
            "zst" | "zstd" if value.contains(".tar.") => ArchiveType::TarZst,
            _ => ArchiveType::Unknown,
        }
    }
}

pub struct MediaResource<Resource> {
    pub resource: Resource,
    pub media_type: MediaType,
}

pub enum MediaType {
    Audio,
    Video,
    Unknown,
}

impl From<String> for MediaType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "mp3" | "wav" | "flac" | "aac" | "ogg" => MediaType::Audio,
            "mp4" | "avi" | "mov" | "wmv" | "flv" | "mkv" => MediaType::Video,
            _ => MediaType::Unknown,
        }
    }
}

pub enum UniformResource<Resource> {
    CapturableExec(CapturableExecResource<Resource>),
    Html(HtmlResource<Resource>),
    Image(ImageResource<Resource>),
    Json(JsonResource<Resource>),
    JsonableText(JsonableTextResource<Resource>),
    Markdown(MarkdownResource<Resource>),
    PlainText(PlainTextResource<Resource>),
    SourceCode(SourceCodeResource<Resource>),
    Xml(XmlResource<Resource>),
    Xsv(XSVResource<Resource>),
    OfficeFile(OfficeFileResource<Resource>),
    Archive(ArchiveResource<Resource>),
    Media(MediaResource<Resource>),
    Unknown(Resource, Option<String>),
}
