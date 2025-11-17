use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use bitflags::bitflags;

use regex::Captures;
use regex::Regex;
use resource_type::{capexec::CapturableExecutable, ContentResource, UniformResource};
use rusqlite::{Connection, Result as RusqliteResult};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sha1::{Digest, Sha1};

use crate::frontmatter::frontmatter;
use crate::file_detection::{FileTypeDetector, FileDetectionConfig};
use crate::shell::*;
use common::query_sql_rows_no_args;

mod attachment;

pub mod collection;
pub mod file_detection;
pub mod frontmatter;
pub mod resource_type;
pub mod shell;
pub mod transform;

pub use attachment::{Attachment, AttachmentExtraction};

// See src/resources.states.puml for PlantUML specification of the state machine

pub trait BinaryContent {
    fn content_digest_hash(&self) -> &str;
    fn content_binary(&self) -> &Vec<u8>;
}

pub type FrontmatterComponents = (
    crate::frontmatter::FrontmatterNature,
    Option<String>,
    Result<JsonValue, Box<dyn Error>>,
    String,
);

pub trait TextContent {
    fn content_digest_hash(&self) -> &str;
    fn content_text(&self) -> &str;
    fn frontmatter(&self) -> FrontmatterComponents;
}

pub type BinaryContentSupplier = Box<dyn Fn() -> Result<Box<dyn BinaryContent>, Box<dyn Error>>>;
pub type TextContentSupplier = Box<dyn Fn() -> Result<Box<dyn TextContent>, Box<dyn Error>>>;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
    pub struct EncounterableResourceFlags: u32 {
        const CONTENT_ACQUIRABLE    = 0b00000001;
        const IGNORE_RESOURCE       = EncounterableResourceFlags::CONTENT_ACQUIRABLE.bits() << 1;
        const CAPTURABLE_EXECUTABLE = EncounterableResourceFlags::IGNORE_RESOURCE.bits() << 1;
        const CAPTURABLE_SQL        = EncounterableResourceFlags::CAPTURABLE_EXECUTABLE.bits() << 1;
        const CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN = EncounterableResourceFlags::CAPTURABLE_SQL.bits() << 1;
        const CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN_LOG = EncounterableResourceFlags::CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN.bits() << 1;
        const CONTENT_ACQUIRABLE_METADATA = EncounterableResourceFlags::CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN.bits() << 1;
        const CONTENT_REPLACE_JSON_LINES = EncounterableResourceFlags::CONTENT_ACQUIRABLE_METADATA.bits() << 1;
        

        // all the above are considered "common flags", this const is the "last" common
        const TERMINAL_COMMON = EncounterableResourceFlags::CONTENT_REPLACE_JSON_LINES.bits();

        // add any special ContentResource-only flags after this, starting with TERMINAL_COMMON
    }

    // EncounteredResourceFlags "inherits" flags from EncounterableResourceFlags
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
    pub struct EncounteredResourceFlags: u32 {
        const CONTENT_ACQUIRABLE    = EncounterableResourceFlags::CONTENT_ACQUIRABLE.bits();
        const IGNORE_RESOURCE       = EncounterableResourceFlags::IGNORE_RESOURCE.bits();
        const CAPTURABLE_EXECUTABLE = EncounterableResourceFlags::CAPTURABLE_EXECUTABLE.bits();
        const CAPTURABLE_SQL        = EncounterableResourceFlags::CAPTURABLE_SQL.bits();
        const CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN = EncounterableResourceFlags::CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN.bits();
        const CONTENT_ACQUIRABLE_METADATA = EncounterableResourceFlags::CONTENT_ACQUIRABLE_METADATA.bits();
        const CONTENT_REPLACE_JSON_LINES = EncounterableResourceFlags::CONTENT_REPLACE_JSON_LINES.bits();
        const TERMINAL_INHERITED    = EncounterableResourceFlags::TERMINAL_COMMON.bits();

        // these flags are not "common" and are specific to EncounteredResourceFlags
        const IS_FILE                  = EncounteredResourceFlags::TERMINAL_INHERITED.bits() << 1;
        const IS_DIRECTORY             = EncounteredResourceFlags::IS_FILE.bits() << 1;
        const IS_SYMLINK               = EncounteredResourceFlags::IS_DIRECTORY.bits() << 1;
    }

    // ContentResourceFlags "inherits" flags from EncounteredResourceFlags
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
    pub struct ContentResourceFlags: u32 {
        const CONTENT_ACQUIRABLE    = EncounteredResourceFlags::CONTENT_ACQUIRABLE.bits();
        const IGNORE_RESOURCE       = EncounteredResourceFlags::IGNORE_RESOURCE.bits();
        const CAPTURABLE_EXECUTABLE = EncounteredResourceFlags::CAPTURABLE_EXECUTABLE.bits();
        const CAPTURABLE_SQL        = EncounteredResourceFlags::CAPTURABLE_SQL.bits();
        const CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN = EncounteredResourceFlags::CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN.bits();
        const CONTENT_ACQUIRABLE_METADATA = EncounteredResourceFlags::CONTENT_ACQUIRABLE_METADATA.bits();
        const CONTENT_REPLACE_JSON_LINES = EncounteredResourceFlags::CONTENT_REPLACE_JSON_LINES.bits();
        const TERMINAL_INHERITED    = EncounteredResourceFlags::TERMINAL_INHERITED.bits();

        // add any special ContentResource-only flags after this, starting with TERMINAL_INHERITED
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourcePathRewriteRule {
    #[serde(with = "serde_regex")]
    pub regex: Regex,
    pub replace: String,
}

impl Default for ResourcePathRewriteRule {
    fn default() -> Self {
        Self {
            regex: Regex::new("").unwrap(),
            replace: Default::default(),
        }
    }
}

impl ResourcePathRewriteRule {
    pub fn _is_match(&self, text: &str) -> Option<String> {
        if let Some(caps) = self.regex.captures(text) {
            if let Some(nature) = caps.name("nature") {
                return Some(nature.as_str().to_string());
            }
        }
        None
    }

    pub fn rewritten_text(&self, text: &str) -> Option<String> {
        if let Some(_caps) = self.regex.captures(text) {
            let rewritten_text = self
                .regex
                .replace(text, |_caps: &Captures| self.replace.to_string());
            return Some(rewritten_text.to_string());
        }
        None
    }
}

// "?P<nature>" in the `nature` field means read it from the Regex via group capture
const PFRE_READ_NATURE_FROM_REGEX: &str = "?P<nature>";
const PFRE_READ_NATURE_FROM_REGEX_CAPTURE: &str = "nature";

const DEFAULT_IGNORE_PATHS_REGEX_PATTERNS: [&str; 1] = [r"/(\.git|node_modules)/"];
const DEFAULT_ACQUIRE_CONTENT_EXTNS_REGEX_PATTERNS: [&str; 1] = [
    r"\.(?P<nature>md|mdx|html|json|jsonc|puml|txt|toml|yml|yaml|xml|tap|csv|tsv|ssv|psv|tm7|js|ts|bat|sh|rb|py|ps1|php|java|jpg|jpeg|png|gif|bmp|tiff|svg|webp|mp4|mp3|xlsx|xls|ods|pptx|ppt|doc|zip)$",
];
const DEFAULT_MARKITDOWN_TRANSFORM_REGEX_PATTERNS: [&str; 1] =
    [r"\.(?P<nature>pdf|docx|pptx|ppt|doc)$"];
const DEFAULT_METADATA_EXTRACT_REGEX_PATTERNS: [&str; 4] = [
    r"\.(?P<nature>pdf|docx|xlsx|xls|ods|pptx|ppt|doc)$",
    r"\.(?P<nature>jpg|jpeg|png|gif|bmp|tiff|svg|webp)$",
    r"\.(?P<nature>mp4|mp3)$",
    r"\.(?P<nature>zip)$",
];
const DEFAULT_CAPTURE_EXEC_REGEX_PATTERNS: [&str; 1] = [r"surveilr\[(?P<nature>[^\]]*)\]"];
const DEFAULT_CAPTURE_SQL_EXEC_REGEX_PATTERNS: [&str; 1] = [r"surveilr-SQL"];
const DEFAULT_JSONL_REGEX_PATTERNS: [&str; 1] = [r"\.(?P<nature>jsonl)$"];

// Rewrite patterns will look for a single capture group and replace it in the
// path (allows "rewriting" of extensions / nature to allow "aliases"). Rewritten
// extensions are only used for nature lookups, original text remains unchanged.
// Rewrite rules are best for cases where you want an extension to "act like"
// another extension.
const DEFAULT_REWRITE_NATURE_PATTERNS: [(&str, &str); 3] = [
    (r"(\.plantuml)$", ".puml"),
    (r"(\.text)$", ".txt"),
    (r"(\.yaml)$", ".yml"),
];

// this file is similar to .gitignore and, if it appears in a directory or
// parent, it allows `surveilr` to ignore globs specified within it
const SMART_IGNORE_CONF_FILES: [&str; 1] = [".surveilr_ignore"];

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct PersistableFlaggableRegEx {
    pub regex: String,          // untyped to make it easier to serialize/deserialize
    pub flags: String,          // untyped to make it easier to serialize/deserialize
    pub nature: Option<String>, // if this is ?P<nature> then we read nature from reg-ex otherwise it's forced
}

#[derive(Clone, Serialize, Deserialize)]
pub struct EncounterableResourcePathRules {
    pub flaggables: Vec<PersistableFlaggableRegEx>,
    pub rewrite_nature_regexs: Vec<ResourcePathRewriteRule>,
    pub smart_ignore_conf_files: Vec<String>,
}

query_sql_rows_no_args!(
    ur_ingest_resource_path_match_rules_default,
    r"  SELECT regex, flags, nature, description
          FROM ur_ingest_resource_path_match_rule
         WHERE namespace = 'default'
      ORDER BY priority ";
    regex: String,
    flags: String,
    nature: Option<String>,
    description: String
);

query_sql_rows_no_args!(
    ur_ingest_resource_path_rewrite_rules_default,
    r"  SELECT regex, replace, description
          FROM ur_ingest_resource_path_rewrite_rule
         WHERE namespace = 'default'
      ORDER BY priority ";
    regex: String,
    replace: String,
    description: String
);

impl Default for EncounterableResourcePathRules {
    fn default() -> Self {
        let ignore = DEFAULT_IGNORE_PATHS_REGEX_PATTERNS.map(|p| PersistableFlaggableRegEx {
            regex: p.to_string(),
            flags: "IGNORE_RESOURCE".to_string(),
            nature: None,
        });
        let content_acquirable =
            DEFAULT_ACQUIRE_CONTENT_EXTNS_REGEX_PATTERNS.map(|p| PersistableFlaggableRegEx {
                regex: p.to_string(),
                flags: "CONTENT_ACQUIRABLE".to_string(),
                nature: Some(PFRE_READ_NATURE_FROM_REGEX.to_string()),
            });
        let markitdown_transform =
            DEFAULT_MARKITDOWN_TRANSFORM_REGEX_PATTERNS.map(|p| PersistableFlaggableRegEx {
                regex: p.to_string(),
                flags: "CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN | CONTENT_ACQUIRABLE_METADATA".to_string(),
                nature: Some(PFRE_READ_NATURE_FROM_REGEX.to_string()),
            });
        let metadata_extract = DEFAULT_METADATA_EXTRACT_REGEX_PATTERNS
            .iter()
            .skip(1) // Skip PDF/DOCX (handled by markitdown_transform)
            .map(|p| PersistableFlaggableRegEx {
                regex: p.to_string(),
                flags: "CONTENT_ACQUIRABLE | CONTENT_ACQUIRABLE_METADATA".to_string(),
                nature: Some(PFRE_READ_NATURE_FROM_REGEX.to_string()),
            })
            .collect::<Vec<_>>();
        let capturable_executables =
            DEFAULT_CAPTURE_EXEC_REGEX_PATTERNS.map(|p| PersistableFlaggableRegEx {
                regex: p.to_string(),
                flags: "CAPTURABLE_EXECUTABLE".to_string(),
                nature: Some(PFRE_READ_NATURE_FROM_REGEX.to_string()),
            });
        let capturable_executables_sql =
            DEFAULT_CAPTURE_SQL_EXEC_REGEX_PATTERNS.map(|p| PersistableFlaggableRegEx {
                regex: p.to_string(),
                flags: "CAPTURABLE_EXECUTABLE | CAPTURABLE_SQL".to_string(),
                nature: None,
            });
        let jsonl_content_replace = 
            DEFAULT_JSONL_REGEX_PATTERNS.map(|p| PersistableFlaggableRegEx {
                regex: p.to_string(),
                flags: "CONTENT_ACQUIRABLE | CONTENT_REPLACE_JSON_LINES".to_string(),
                nature: Some(PFRE_READ_NATURE_FROM_REGEX.to_string()),
            });

        // using strings to set flags to show how to obtain rules from DB/external
        let flaggables_iter = ignore
            .into_iter()
            .chain(markitdown_transform)
            .chain(metadata_extract)
            .chain(content_acquirable)
            .chain(capturable_executables)
            .chain(capturable_executables_sql)
            .chain(jsonl_content_replace);

        EncounterableResourcePathRules {
            flaggables: flaggables_iter.collect(),
            rewrite_nature_regexs: DEFAULT_REWRITE_NATURE_PATTERNS
                .map(|p| ResourcePathRewriteRule {
                    regex: Regex::new(p.0).unwrap(),
                    replace: p.1.to_string(),
                })
                .to_vec(),
            smart_ignore_conf_files: SMART_IGNORE_CONF_FILES.map(|s| s.to_string()).to_vec(),
        }
    }
}

impl EncounterableResourcePathRules {
    pub fn default_from_conn(conn: &Connection) -> rusqlite::Result<Self> {
        let mut flaggables: Vec<PersistableFlaggableRegEx> = vec![];
        ur_ingest_resource_path_match_rules_default(conn, |_, regex, flags, nature, _| {
            flaggables.push(PersistableFlaggableRegEx {
                regex,
                flags,
                nature,
            });
            Ok(())
        })?;

        let mut rewrite_nature_regexs: Vec<ResourcePathRewriteRule> = vec![];
        ur_ingest_resource_path_rewrite_rules_default(conn, |_, regex, replace, _| {
            rewrite_nature_regexs.push(ResourcePathRewriteRule {
                regex: regex::Regex::new(&regex).unwrap(),
                replace,
            });
            Ok(())
        })?;

        Ok(EncounterableResourcePathRules {
            flaggables,
            rewrite_nature_regexs,
            smart_ignore_conf_files: SMART_IGNORE_CONF_FILES.map(|s| s.to_string()).to_vec(),
        })
    }

    pub fn _from_json_text(json_text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json_text)
    }

    pub fn _persistable_json_text(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

#[derive(Debug, Clone)]
pub struct EncounterableResourceClass {
    pub flags: EncounterableResourceFlags,
    pub nature: Option<String>,
}

pub trait EncounterableResourceUriClassifier {
    fn classify(&self, uri: &str, class: &mut EncounterableResourceClass) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlaggableRegEx {
    #[serde(with = "serde_regex")]
    pub regex: regex::Regex, // untyped to make it easier to serialize/deserialize
    pub flags: EncounterableResourceFlags, // untyped to make it easier to serialize/deserialize
    pub nature: Option<String>,            // either None, `?P<nature>` or the actual nature
}

impl FlaggableRegEx {
    pub fn from_persistable(pfre: &PersistableFlaggableRegEx) -> anyhow::Result<Self> {
        Ok(FlaggableRegEx {
            regex: regex::Regex::new(&pfre.regex)?,
            flags: bitflags::parser::from_str(&pfre.flags)
                .map_err(|e| anyhow::Error::msg(format!("{e}")))?,
            nature: pfre.nature.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncounterableResourcePathClassifier {
    pub flaggables: Vec<FlaggableRegEx>,
    pub rewrite_path_regexs: Vec<ResourcePathRewriteRule>, // we need to capture `nature` so we loop through each one
    pub smart_ignore_conf_files: Vec<String>,
    #[serde(skip)]
    pub file_detector: Option<FileTypeDetector>,
}

impl Default for EncounterableResourcePathClassifier {
    fn default() -> Self {
        let erpr = EncounterableResourcePathRules::default();
        let mut classifier = EncounterableResourcePathClassifier::from_path_rules(erpr).unwrap();
        classifier.file_detector = Some(FileTypeDetector::new(FileDetectionConfig::default()));
        classifier
    }
}

impl EncounterableResourcePathClassifier {
    pub fn from_path_rules(erpr: EncounterableResourcePathRules) -> anyhow::Result<Self> {
        let mut flaggables: Vec<FlaggableRegEx> = vec![];
        for f in &erpr.flaggables {
            flaggables.push(FlaggableRegEx::from_persistable(f)?)
        }

        let rewrite_nature_regexs = erpr.rewrite_nature_regexs.to_vec();
        Ok(EncounterableResourcePathClassifier {
            flaggables,
            rewrite_path_regexs: rewrite_nature_regexs,
            smart_ignore_conf_files: erpr.smart_ignore_conf_files.to_owned(),
            file_detector: None, // Will be set in Default or explicitly
        })
    }

    pub fn default_from_conn(conn: &Connection) -> anyhow::Result<Self> {
        let rules = EncounterableResourcePathRules::default_from_conn(conn)?;
        let mut classifier = Self::from_path_rules(rules)?;
        classifier.file_detector = Some(FileTypeDetector::new(FileDetectionConfig::default()));
        Ok(classifier)
    }

    pub fn add_ignore_exact(&mut self, pattern: &str) {
        self.flaggables.push(FlaggableRegEx {
            regex: regex::Regex::new(format!("^{}$", regex::escape(pattern)).as_str()).unwrap(),
            flags: EncounterableResourceFlags::IGNORE_RESOURCE,
            nature: None,
        });
    }

    pub fn set_file_detection_config(&mut self, config: FileDetectionConfig) {
        self.file_detector = Some(FileTypeDetector::new(config));
    }

    pub fn disable_magika(&mut self) {
        if let Some(detector) = &mut self.file_detector {
            *detector = FileTypeDetector::new(FileDetectionConfig {
                use_magika: false,
                magika_fallback_to_regex: true,
            });
        }
    }

    pub fn as_formatted_tables(&self) -> (comfy_table::Table, comfy_table::Table) {
        let mut flaggables: comfy_table::Table =
            common::format::prepare_table(vec!["Regex", "Flags", "Nature"]);
        for f in &self.flaggables {
            flaggables.add_row(vec![
                f.regex.to_string(),
                format!("{:?}", f.flags),
                f.nature.clone().unwrap_or("".to_string()),
            ]);
        }

        let mut rewrite_path_regexs: comfy_table::Table =
            common::format::prepare_table(vec!["Rewrite Regex", "Replace With"]);
        for rprr in &self.rewrite_path_regexs {
            rewrite_path_regexs.add_row(vec![rprr.regex.to_string(), rprr.replace.to_string()]);
        }

        (flaggables, rewrite_path_regexs)
    }

}

impl EncounterableResourceUriClassifier for EncounterableResourcePathClassifier {
    fn classify(&self, text: &str, class: &mut EncounterableResourceClass) -> bool {
        // First try Magika file type detection if available
        if let Some(detector) = &self.file_detector {
            if let Ok(Some(detected_nature)) = detector.detect_file_type(text) {
                // Set appropriate flags based on detected file type
                if Self::set_flags_from_nature(&detected_nature, class) {
                    class.nature = Some(detected_nature);
                    return true;
                }
            }
        }

        // Fallback to existing regex-based classification
        for rnr in &self.rewrite_path_regexs {
            if let Some(rewritten_text) = rnr.rewritten_text(text) {
                // since we've rewritten the text, now recursively determine class
                // using the new path/text
                return self.classify(&rewritten_text, class);
            }
        }

        for f in &self.flaggables {
            if let Some(potential_nature) = &f.nature {
                // if the nature is "?P<nature>" it means that we want to read nature from Regex
                if potential_nature == PFRE_READ_NATURE_FROM_REGEX {
                    if let Some(caps) = f.regex.captures(text) {
                        if let Some(nature) = caps.name(PFRE_READ_NATURE_FROM_REGEX_CAPTURE) {
                            class.flags.insert(f.flags);
                            class.nature = Some(nature.as_str().to_string());
                            return true;
                        }
                    }
                } else {
                    // Since nature is NOT "?P<nature>", we take the nature value literally
                    class.flags.insert(f.flags);
                    class.nature = Some(potential_nature.clone());
                    return true;
                }
            } else if f.regex.is_match(text) {
                class.flags.insert(f.flags);
                return true;
            }
        }

        false
    }
}

impl EncounterableResourcePathClassifier {
    fn set_flags_from_nature(nature: &str, class: &mut EncounterableResourceClass) -> bool {
        // Map detected file nature to appropriate flags
        match nature.to_lowercase().as_str() {
            "md" | "mdx" | "html" | "json" | "jsonc" | "txt" | "toml" | "yml" | "yaml" 
            | "xml" | "tap" | "csv" | "tsv" | "ssv" | "psv" | "js" | "ts" | "py" | "sh" 
            | "bat" | "rb" | "ps1" | "php" | "java" | "rs" => {
                class.flags.insert(EncounterableResourceFlags::CONTENT_ACQUIRABLE);
                true
            }
            "pdf" | "docx" | "pptx" | "ppt" | "doc" => {
                class.flags.insert(EncounterableResourceFlags::CONTENT_ACQUIRABLE 
                    | EncounterableResourceFlags::CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN
                    | EncounterableResourceFlags::CONTENT_ACQUIRABLE_METADATA);
                true
            }
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tiff" | "svg" | "webp"
            | "mp4" | "mp3" | "xlsx" | "xls" | "ods" | "zip" => {
                class.flags.insert(EncounterableResourceFlags::CONTENT_ACQUIRABLE 
                    | EncounterableResourceFlags::CONTENT_ACQUIRABLE_METADATA);
                true
            }
            "jsonl" => {
                class.flags.insert(EncounterableResourceFlags::CONTENT_ACQUIRABLE 
                    | EncounterableResourceFlags::CONTENT_REPLACE_JSON_LINES);
                true
            }
            _ => false // Unknown type, let fallback handle it
        }
    }
}

pub trait UniformResourceSupplier<Resource> {
    fn uniform_resource(
        &self,
        rs: Resource,
    ) -> Result<Box<UniformResource<Resource>>, Box<dyn Error>>;
}

pub trait UriNatureSupplier<Resource> {
    fn uri(&self) -> &String;
    fn nature(&self) -> &Option<String>;
}

impl UriNatureSupplier<ContentResource> for UniformResource<ContentResource> {
    fn uri(&self) -> &String {
        match self {
            UniformResource::CapturableExec(cer) => &cer.resource.uri,
            UniformResource::Html(html) => &html.resource.uri,
            UniformResource::Image(img) => &img.resource.uri,
            UniformResource::Json(json) => &json.resource.uri,
            UniformResource::JsonableText(json) => &json.resource.uri,
            UniformResource::Markdown(md) => &md.resource.uri,
            UniformResource::PlainText(txt) => &txt.resource.uri,
            UniformResource::SourceCode(sc) => &sc.resource.uri,
            UniformResource::Xml(xml) => &xml.resource.uri,
            UniformResource::Xsv(xsv) => &xsv.resource.uri,
            UniformResource::OfficeFile(file) => &file.resource.uri,
            UniformResource::Archive(archive) => &archive.resource.uri,
            UniformResource::Media(media) => &media.resource.uri,
            UniformResource::Unknown(cr, _alternate) => &cr.uri,
        }
    }

    fn nature(&self) -> &Option<String> {
        match self {
            UniformResource::CapturableExec(cer) => &cer.resource.nature,
            UniformResource::Html(html) => &html.resource.nature,
            UniformResource::Image(img) => &img.resource.nature,
            UniformResource::Json(json) => &json.resource.nature,
            UniformResource::JsonableText(jsonable) => &jsonable.resource.nature,
            UniformResource::Markdown(md) => &md.resource.nature,
            UniformResource::PlainText(txt) => &txt.resource.nature,
            UniformResource::SourceCode(sc) => &sc.resource.nature,
            UniformResource::Xml(xml) => &xml.resource.nature,
            UniformResource::Xsv(xsv) => &xsv.resource.nature,
            UniformResource::OfficeFile(file) => &file.resource.nature,
            UniformResource::Archive(archive) => &archive.resource.nature,
            UniformResource::Media(media) => &media.resource.nature,
            UniformResource::Unknown(_cr, _alternate) => &None::<String>,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResourceBinaryContent {
    pub hash: String,
    pub binary: Vec<u8>,
}

impl BinaryContent for ResourceBinaryContent {
    fn content_digest_hash(&self) -> &str {
        &self.hash
    }

    fn content_binary(&self) -> &Vec<u8> {
        &self.binary
    }
}

#[derive(Debug, Clone)]
pub struct ResourceTextContent {
    pub hash: String,
    pub text: String,
}

impl TextContent for ResourceTextContent {
    fn content_digest_hash(&self) -> &str {
        &self.hash
    }

    fn content_text(&self) -> &str {
        &self.text
    }

    fn frontmatter(&self) -> FrontmatterComponents {
        frontmatter(&self.text)
    }
}

#[derive(Debug)]
pub struct EncounteredResourceMetaData {
    pub flags: EncounteredResourceFlags,
    pub nature: Option<String>,
    pub file_size: u64,
    pub created_at: Option<chrono::prelude::DateTime<chrono::prelude::Utc>>,
    pub last_modified_at: Option<chrono::prelude::DateTime<chrono::prelude::Utc>>,
}

impl EncounteredResourceMetaData {
    pub fn from_fs_path(fs_path: &Path) -> anyhow::Result<EncounteredResourceMetaData> {
        let mut flags = EncounteredResourceFlags::empty();
        let file_size: u64;
        let created_at: Option<chrono::prelude::DateTime<chrono::prelude::Utc>>;
        let last_modified_at: Option<chrono::prelude::DateTime<chrono::prelude::Utc>>;

        match fs::metadata(fs_path) {
            Ok(metadata) => {
                flags.set(EncounteredResourceFlags::IS_FILE, metadata.is_file());
                flags.set(EncounteredResourceFlags::IS_DIRECTORY, metadata.is_dir());
                flags.set(EncounteredResourceFlags::IS_SYMLINK, metadata.is_symlink());
                file_size = metadata.len();
                created_at = metadata
                    .created()
                    .ok()
                    .map(chrono::DateTime::<chrono::Utc>::from);
                last_modified_at = metadata
                    .modified()
                    .ok()
                    .map(chrono::DateTime::<chrono::Utc>::from);
            }
            Err(err) => {
                let context = format!("ResourceContentMetaData::from_fs_path({fs_path:?})",);
                return Err(anyhow::Error::new(err).context(context));
            }
        }

        let nature = fs_path
            .extension()
            .map(|ext| ext.to_string_lossy().to_string());

        Ok(EncounteredResourceMetaData {
            flags,
            nature,
            file_size,
            created_at,
            last_modified_at,
        })
    }

    pub fn from_vfs_path(vfs_path: &vfs::VfsPath) -> anyhow::Result<EncounteredResourceMetaData> {
        let mut flags = EncounteredResourceFlags::empty();

        let metadata = match vfs_path.metadata() {
            Ok(metadata) => {
                match metadata.file_type {
                    vfs::VfsFileType::File => {
                        flags.insert(EncounteredResourceFlags::IS_FILE);
                    }
                    vfs::VfsFileType::Directory => {
                        flags.insert(EncounteredResourceFlags::IS_DIRECTORY);
                    }
                };
                metadata
            }
            Err(err) => {
                let context = format!("ResourceContentMetaData::from_vfs_path({vfs_path:?})");
                return Err(anyhow::Error::new(err).context(context));
            }
        };

        let nature = vfs_path
            .as_str()
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_string());

        Ok(EncounteredResourceMetaData {
            flags,
            nature,
            file_size: metadata.len,
            created_at: None,
            last_modified_at: None,
        })
    }
}

pub struct EncounteredResourceContentSuppliers {
    pub text: Option<TextContentSupplier>,
    pub binary: Option<BinaryContentSupplier>,
}

impl EncounteredResourceContentSuppliers {
    pub fn from_fs_path(
        fs_path: &Path,
        erc: &EncounterableResourceClass,
    ) -> EncounteredResourceContentSuppliers {
        let binary: Option<BinaryContentSupplier>;
        let text: Option<TextContentSupplier>;
        if erc
            .flags
            .contains(EncounterableResourceFlags::CONTENT_ACQUIRABLE)
        {
            let path_cbs = fs_path.to_string_lossy().to_string(); // Clone for the first closure
            binary = Some(Box::new(
                move || -> Result<Box<dyn BinaryContent>, Box<dyn Error>> {
                    let mut binary = Vec::new();
                    let mut file = fs::File::open(&path_cbs)?;
                    file.read_to_end(&mut binary)?;

                    let hash = {
                        let mut hasher = Sha1::new();
                        hasher.update(&binary);
                        format!("{:x}", hasher.finalize())
                    };

                    Ok(Box::new(ResourceBinaryContent { hash, binary }) as Box<dyn BinaryContent>)
                },
            ));

            let path_cts = fs_path.to_string_lossy().to_string(); // Clone for the second closure
            text = Some(Box::new(
                move || -> Result<Box<dyn TextContent>, Box<dyn Error>> {
                    let text = {
                        let mut content = String::new();
                        let mut file = fs::File::open(&path_cts)?;
                        file.read_to_string(&mut content)?;
                        content
                    };

                    let hash = {
                        let mut hasher = Sha1::new();
                        hasher.update(&text);
                        format!("{:x}", hasher.finalize())
                    };

                    Ok(Box::new(ResourceTextContent { hash, text }) as Box<dyn TextContent>)
                },
            ));
        } else {
            binary = None;
            text = None;
        }

        EncounteredResourceContentSuppliers { binary, text }
    }

    pub fn from_vfs_path(
        vfs_path: &vfs::VfsPath,
        erc: &EncounterableResourceClass,
    ) -> EncounteredResourceContentSuppliers {
        let binary: Option<BinaryContentSupplier>;
        let text: Option<TextContentSupplier>;

        if erc
            .flags
            .contains(EncounterableResourceFlags::CONTENT_ACQUIRABLE)
        {
            let path_clone_cbs = vfs_path.clone();
            binary = Some(Box::new(
                move || -> Result<Box<dyn BinaryContent>, Box<dyn Error>> {
                    let mut binary = Vec::new();
                    let mut file = path_clone_cbs.open_file()?;
                    file.read_to_end(&mut binary)?;

                    let hash = {
                        let mut hasher = Sha1::new();
                        hasher.update(&binary);
                        format!("{:x}", hasher.finalize())
                    };

                    Ok(Box::new(ResourceBinaryContent { hash, binary }) as Box<dyn BinaryContent>)
                },
            ));

            let path_clone_cts = vfs_path.clone();
            text = Some(Box::new(
                move || -> Result<Box<dyn TextContent>, Box<dyn Error>> {
                    let mut text = String::new();
                        let mut file = path_clone_cts.open_file()?;
                    file.read_to_string(&mut text)?;

                    let hash = {
                        let mut hasher = Sha1::new();
                        hasher.update(&text);
                        format!("{:x}", hasher.finalize())
                    };

                    Ok(Box::new(ResourceTextContent { hash, text }) as Box<dyn TextContent>)
                },
            ));
        } else {
            text = None;
            binary = None;
        }

        EncounteredResourceContentSuppliers { text, binary }
    }
}

pub enum EncounterableResource {
    WalkDir(walkdir::DirEntry),
    SmartIgnore(ignore::DirEntry),
    Vfs(vfs::VfsPath),
    DenoTaskShellLine(String, Option<String>, String),
}

impl EncounterableResource {
    /// Parses a given string input as a JSON value and returns a DenoTaskShellLine.
    ///
    /// # Arguments
    ///
    /// * `line` - A string slice that represents either a JSON object or a plain text.
    ///
    /// # Returns
    ///
    /// DenoTaskShellLine:
    /// - The first string value found in the JSON object, or the entire input string if not a JSON object.
    /// - An `Option<String>` containing the key corresponding to the first string value, or `None` if the input is not a JSON object or doesn't contain a string value.
    /// - A string that is either `"json"` or the value of the `"nature"` key in the JSON object, if present.
    pub fn from_deno_task_shell_line(line: impl AsRef<str>) -> EncounterableResource {
        let default_nature = "json".to_string();
        let (commands, identity, nature) = match serde_json::from_str::<JsonValue>(line.as_ref()) {
            Ok(parsed) => {
                if let Some(obj) = parsed.as_object() {
                    let mut task: String = "no task found".to_string();
                    let mut identity: Option<String> = None;
                    let mut nature = default_nature.clone();
                    obj.iter()
                        .filter(|(_, v)| v.is_string())
                        .for_each(|(key, value)| {
                            if key == "nature" {
                                nature = JsonValue::as_str(value)
                                    .unwrap_or(default_nature.as_str())
                                    .to_string();
                            } else {
                                task = JsonValue::as_str(value)
                                    .unwrap_or(default_nature.as_str())
                                    .to_string();
                                identity = Some(key.to_owned());
                            }
                        });

                    (task, identity, nature)
                } else {
                    (line.as_ref().to_owned(), None, default_nature)
                }
            }
            Err(_) => (line.as_ref().to_owned(), None, default_nature),
        };
        EncounterableResource::DenoTaskShellLine(commands, identity, nature)
    }
}

pub enum EncounteredResource<T> {
    Ignored(String, EncounterableResourceClass),
    NotFound(String, EncounterableResourceClass),
    NotFile(String, EncounterableResourceClass),
    Resource(T, EncounterableResourceClass),
    CapturableExec(T, CapturableExecutable, EncounterableResourceClass),
}

impl ShellExecutive for EncounterableResource {
    fn execute(&self, std_in: ShellStdIn) -> anyhow::Result<ShellResult> {
        execute_subprocess(self.uri(), std_in)
    }
}

impl EncounterableResource {
    pub fn uri(&self) -> String {
        match self {
            EncounterableResource::WalkDir(de) => de.path().to_string_lossy().to_string(),
            EncounterableResource::SmartIgnore(de) => de.path().to_string_lossy().to_string(),
            EncounterableResource::Vfs(path) => path.as_str().to_string(),
            EncounterableResource::DenoTaskShellLine(line, identity, _) => {
                identity.to_owned().unwrap_or(line.as_str().to_string())
            }
        }
    }

    pub fn meta_data(&self) -> anyhow::Result<EncounteredResourceMetaData> {
        match self {
            EncounterableResource::WalkDir(de) => {
                EncounteredResourceMetaData::from_fs_path(de.path())
            }
            EncounterableResource::SmartIgnore(de) => {
                EncounteredResourceMetaData::from_fs_path(de.path())
            }
            EncounterableResource::Vfs(path) => EncounteredResourceMetaData::from_vfs_path(path),
            EncounterableResource::DenoTaskShellLine(_, _, nature) => {
                Ok(EncounteredResourceMetaData {
                    flags: EncounteredResourceFlags::empty(),
                    nature: Some(nature.clone()),
                    file_size: 0,
                    created_at: None,
                    last_modified_at: None,
                })
            }
        }
    }

    pub fn content_suppliers(
        &self,
        options: &EncounterableResourceClass,
    ) -> EncounteredResourceContentSuppliers {
        match self {
            EncounterableResource::WalkDir(de) => {
                EncounteredResourceContentSuppliers::from_fs_path(de.path(), options)
            }
            EncounterableResource::SmartIgnore(de) => {
                EncounteredResourceContentSuppliers::from_fs_path(de.path(), options)
            }
            EncounterableResource::Vfs(path) => {
                EncounteredResourceContentSuppliers::from_vfs_path(path, options)
            }
            EncounterableResource::DenoTaskShellLine(_, _, _) => {
                EncounteredResourceContentSuppliers {
                    text: None,
                    binary: None,
                }
            }
        }
    }

    pub fn encountered(
        &self,
        erc: &EncounterableResourceClass,
    ) -> EncounteredResource<ContentResource> {
        let uri = self.uri();

        if erc
            .flags
            .contains(EncounterableResourceFlags::IGNORE_RESOURCE)
        {
            return EncounteredResource::Ignored(uri, erc.to_owned());
        }

        let metadata = match self.meta_data() {
            Ok(metadata) => match self {
                EncounterableResource::WalkDir(_)
                | EncounterableResource::SmartIgnore(_)
                | EncounterableResource::Vfs(_) => {
                    if !metadata.flags.contains(EncounteredResourceFlags::IS_FILE) {
                        return EncounteredResource::NotFile(uri, erc.to_owned());
                    }
                    metadata
                }
                EncounterableResource::DenoTaskShellLine(_, _, _) => metadata,
            },
            Err(_) => return EncounteredResource::NotFound(uri, erc.to_owned()),
        };

        let content_suppliers = self.content_suppliers(erc);
        let nature: String;
        match &erc.nature {
            Some(classification_nature) => nature = classification_nature.to_owned(),
            None => match &metadata.nature {
                Some(md_nature) => nature = md_nature.to_owned(),
                None => nature = "json".to_string(),
            },
        }
        let cr: ContentResource = ContentResource {
            flags: ContentResourceFlags::from_bits_truncate(erc.flags.bits()),
            uri: uri.to_string(),
            nature: Some(nature.clone()),
            size: Some(metadata.file_size),
            created_at: metadata.created_at,
            last_modified_at: metadata.last_modified_at,
            content_binary_supplier: content_suppliers.binary,
            content_text_supplier: content_suppliers.text,
        };

        match self {
            EncounterableResource::WalkDir(_)
            | EncounterableResource::SmartIgnore(_)
            | EncounterableResource::Vfs(_) => {
                if erc
                    .flags
                    .contains(EncounterableResourceFlags::CAPTURABLE_EXECUTABLE)
                {
                    EncounteredResource::CapturableExec(
                        cr,
                        CapturableExecutable::from_encountered_content(self, erc),
                        erc.to_owned(),
                    )
                } else {
                    EncounteredResource::Resource(cr, erc.to_owned())
                }
            }
            EncounterableResource::DenoTaskShellLine(_, _, _) => {
                EncounteredResource::CapturableExec(
                    cr,
                    CapturableExecutable::from_encountered_content(self, erc),
                    erc.to_owned(),
                )
            }
        }
    }
}

/// Extracts various path-related information from the given root path and entry.
///
/// # Parameters
///
/// * `root_path` - The root directory path as a reference to a `Path`.
/// * `root_path_entry` - The file or directory entry path as a reference to a `Path`.
///
/// # Returns
///
/// A tuple containing:
/// - `file_path_abs`: Absolute path of `root_path_entry`.
/// - `file_path_rel_parent`: The parent directory of `root_path_entry`.
/// - `file_path_rel`: Path of `root_path_entry` relative to `root_path`.
/// - `file_basename`: The basename of `root_path_entry` (with extension).
/// - `file_extn`: The file extension of `root_path_entry` (without `.`).
///
/// # Errors
///
/// Returns `None` if any of the path conversions fail.
pub fn extract_path_info(
    root_path: &Path,
    root_path_entry: &Path,
) -> Option<(PathBuf, PathBuf, PathBuf, String, Option<String>)> {
    let file_path_abs = root_path_entry.canonicalize().ok()?;
    let file_path_rel_parent = root_path_entry.parent()?.to_path_buf();
    let file_path_rel = root_path_entry.strip_prefix(root_path).ok()?.to_path_buf();
    let file_basename = root_path_entry.file_name()?.to_str()?.to_string();
    let file_extn = root_path_entry
        .extension()
        .and_then(|s| s.to_str())
        .map(String::from);

    Some((
        file_path_abs,
        file_path_rel_parent,
        file_path_rel,
        file_basename,
        file_extn,
    ))
}
