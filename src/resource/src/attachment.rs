use std::ffi::OsStr;

use std::io::Cursor;
use std::io::Read;
use std::path::Path;

use flate2::read::GzDecoder;

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use tar::Archive;
use zip::ZipArchive;

// See src/resources.states.puml for PlantUML specification of the state machine

/// This enum defines how attachments are handled for a resource.
#[derive(Debug, Serialize, Deserialize)]
pub enum AttachmentExtraction {
    /// Put it into `ur_ingest_session_attachment table` only, which corresponds to `--extract-attachment=yes` at the command line.
    AttachmentTable,
    /// Skip extracting attachments, which means the `--extract-attachment` was not passed or set to "no"
    Skip,
    /// Put into both `ur_ingest_session_attachment`` table and `uniform_resource`` table,
    ///  which corresponds to `--extract-attachment=uniform-resource` at the command line.
    UniformResource,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Attachment {
    pub name: Option<String>,
    pub uri: String,
    pub content: Option<Vec<u8>>,
    pub nature: Option<String>,
    pub size: Option<usize>,
    pub checksum: Option<String>,
}

impl Attachment {
    fn get_extension<'a>(&self, filename: &'a str) -> Option<&'a str> {
        Path::new(filename).extension().and_then(OsStr::to_str)
    }

    pub fn decompress(&self) -> anyhow::Result<Option<Vec<Attachment>>> {
        let filename = self
            .name
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("File has no name"))?;

        let content = self
            .content
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No content available"))?;

        // some files don't have extensions, for example executables, so, we just skip
        let ext = match self.get_extension(filename) {
            Some(ext) => ext,
            None => return Ok(None),
        };

        match ext {
            "zip" => self.handle_zip(content),
            "gz" => self.handle_gzip(content),
            _ => Ok(None),
        }
    }

    fn handle_zip(&self, content: &[u8]) -> anyhow::Result<Option<Vec<Attachment>>> {
        let mut sub_attachments = Vec::new();
        let reader = Cursor::new(content);
        let mut archive = ZipArchive::new(reader)?;
        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            if file.is_file() {
                let mut contents = Vec::new();
                file.read_to_end(&mut contents)?;
                let name = file.name().to_string();
                sub_attachments.push(Attachment {
                    name: Some(name.clone()),
                    uri: name.clone(),
                    checksum: self.calculate_checksum(&contents),
                    content: Some(contents),
                    nature: self.get_extension(&name).map(String::from),
                    size: Some(file.size() as usize),
                });
            }
        }
        Ok(Some(sub_attachments))
    }

    fn handle_gzip(&self, content: &[u8]) -> anyhow::Result<Option<Vec<Attachment>>> {
        let mut sub_attachments = Vec::new();

        let filename = self
            .name
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("File has no name"))?;

        if filename.ends_with(".tar.gz") {
            let tar_gz = Cursor::new(content);
            let gz_decoder: GzDecoder<Cursor<&[u8]>> = GzDecoder::new(tar_gz);
            let mut archive = Archive::new(gz_decoder);
            for file in archive.entries()? {
                let mut file = file?;
                let mut contents = Vec::new();
                file.read_to_end(&mut contents)?;

                if file.header().entry_type().is_file() {
                    let file_path = file.path()?;
                    let file_path_str = file_path
                        .to_str()
                        .ok_or_else(|| anyhow::anyhow!("Invalid UTF-8 sequence in file path"))?;

                    sub_attachments.push(Attachment {
                        name: Some(file_path_str.to_string()),
                        uri: file_path_str.to_string(),
                        checksum: self.calculate_checksum(&contents),
                        content: Some(contents),
                        nature: self.get_extension(file_path_str).map(String::from),
                        size: Some(file.size() as usize),
                    });
                }
            }
            // sometimes, a compressed file might not be archive for example files
            // ending in .xml.gz. These should be handles as files themselves
        } else {
            let mut sub_attachments = Vec::new();
            let mut gz_decoder = GzDecoder::new(Cursor::new(content));

            let mut decompressed_contents = Vec::new();
            gz_decoder.read_to_end(&mut decompressed_contents)?;

            let filename = self
                .name
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("File has no name"))?;
            let file_name_without_gz = filename.strip_suffix(".gz").unwrap_or(filename);
            let nature = self.get_extension(file_name_without_gz).map(String::from);

            let checksum = self.calculate_checksum(&decompressed_contents);

            sub_attachments.push(Attachment {
                name: Some(filename.to_string()),
                uri: filename.to_string(),
                checksum,
                content: Some(decompressed_contents),
                nature,
                size: Some(content.len()),
            });
        };

        Ok(Some(sub_attachments))
    }

    fn calculate_checksum(&self, contents: &[u8]) -> Option<String> {
        let mut hasher = Sha1::new();
        hasher.update(contents);
        Some(format!("{:x}", hasher.finalize()))
    }
}
