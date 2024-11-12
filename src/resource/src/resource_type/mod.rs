use anyhow::anyhow;
use chrono::{DateTime, Utc};
use sha1::{Digest, Sha1};

use crate::{BinaryContentSupplier, ContentResourceFlags, TextContentSupplier};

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
            "docx" => OfficeFileType::Docx,
            "doc" => OfficeFileType::Doc,
            "ppt" => OfficeFileType::Ppt,
            "pptx" => OfficeFileType::Pptx,
            _ => OfficeFileType::Unknown,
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
    Unknown(Resource, Option<String>),
}
