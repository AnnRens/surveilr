use std::ffi::OsStr;
use std::io::Cursor;
use std::io::Read;
use std::path::Path;

use flate2::read::GzDecoder;
use zstd::stream::Decoder as ZstdDecoder;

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

    /// Recursively decompresses attachments, including nested archives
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
            "zst" | "zstd" => self.handle_zstd(content),
            _ => Ok(None),
        }
    }

    /// Extracts files from a zip archive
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

                let attachment = Attachment {
                    name: Some(name.clone()),
                    uri: name.clone(),
                    checksum: self.calculate_checksum(&contents),
                    content: Some(contents),
                    nature: self.get_extension(&name).map(String::from),
                    size: Some(file.size() as usize),
                };

                // Try to recursively extract if this is also an archive
                if let Ok(Some(nested_attachments)) = attachment.decompress() {
                    sub_attachments.extend(nested_attachments);
                } else {
                    // If not an archive or extraction failed, add the file itself
                    sub_attachments.push(attachment);
                }
            }
        }

        Ok(Some(sub_attachments))
    }

    /// Extracts files from a gzip archive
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

                    let attachment = Attachment {
                        name: Some(file_path_str.to_string()),
                        uri: file_path_str.to_string(),
                        checksum: self.calculate_checksum(&contents),
                        content: Some(contents),
                        nature: self.get_extension(file_path_str).map(String::from),
                        size: Some(file.size() as usize),
                    };

                    // Try to recursively extract if this is also an archive
                    if let Ok(Some(nested_attachments)) = attachment.decompress() {
                        sub_attachments.extend(nested_attachments);
                    } else {
                        // If not an archive or extraction failed, add the file itself
                        sub_attachments.push(attachment);
                    }
                }
            }
        } else {
            // Handle single file compression
            let mut gz_decoder = GzDecoder::new(Cursor::new(content));

            let mut decompressed_contents = Vec::new();
            gz_decoder.read_to_end(&mut decompressed_contents)?;

            let file_name_without_gz = filename.strip_suffix(".gz").unwrap_or(filename);
            let nature = self.get_extension(file_name_without_gz).map(String::from);
            let checksum = self.calculate_checksum(&decompressed_contents);

            let attachment = Attachment {
                name: Some(file_name_without_gz.to_string()),
                uri: file_name_without_gz.to_string(),
                checksum,
                nature,
                size: Some(decompressed_contents.len()),
                content: Some(decompressed_contents),
            };

            // Check if the decompressed file is itself an archive
            if let Ok(Some(nested_attachments)) = attachment.decompress() {
                sub_attachments.extend(nested_attachments);
            } else {
                sub_attachments.push(attachment);
            }
        };

        Ok(Some(sub_attachments))
    }

    /// Extracts files from a zstd archive
    fn handle_zstd(&self, content: &[u8]) -> anyhow::Result<Option<Vec<Attachment>>> {
        let mut sub_attachments = Vec::new();

        let filename = self
            .name
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("File has no name"))?;

        // First, decompress the zstd content
        let reader = Cursor::new(content);
        let mut zstd_decoder = ZstdDecoder::new(reader)?;
        let mut decompressed_contents = Vec::new();
        zstd_decoder.read_to_end(&mut decompressed_contents)?;

        // Check if the decompressed content is a TAR archive
        // TAR files begin with a header block that has a specific format
        // One way to check is if it starts with a valid file name (for ustar format)
        // or by checking magic number "ustar" at offset 257
        let is_tar = if decompressed_contents.len() >= 512 {
            // Check for "ustar" magic at position 257
            let possible_tar = decompressed_contents.len() >= 257 + 5
                && &decompressed_contents[257..257 + 5] == b"ustar";

            // Even if no magic, try to check if it's a valid tar by other means
            // Most tar entries have valid file names in the first 100 bytes
            // and many fields should contain valid ASCII characters
            let looks_like_tar = decompressed_contents.len() >= 100
                && decompressed_contents[0..100]
                    .iter()
                    .all(|&b| b == 0 || b.is_ascii());

            possible_tar || looks_like_tar
        } else {
            false
        };

        // Handle as a tar archive if detected or if filename suggests it
        if is_tar || filename.ends_with(".tar.zst") || filename.ends_with(".tar.zstd") {
            // Try to process as a tar archive
            let cursor = Cursor::new(&decompressed_contents);
            match Archive::new(cursor).entries() {
                Ok(entries) => {
                    // Successfully parsed as tar, extract files
                    for entry_result in entries {
                        match entry_result {
                            Ok(mut file) => {
                                if file.header().entry_type().is_file() {
                                    let mut file_content = Vec::new();
                                    if let Err(e) = file.read_to_end(&mut file_content) {
                                        eprintln!("Error reading file from tar: {}", e);
                                        continue;
                                    }

                                    if let Ok(file_path) = file.path() {
                                        if let Some(file_path_str) = file_path.to_str() {
                                            let attachment = Attachment {
                                                name: Some(file_path_str.to_string()),
                                                uri: file_path_str.to_string(),
                                                checksum: self.calculate_checksum(&file_content),
                                                nature: self
                                                .get_extension(file_path_str)
                                                .map(String::from),
                                                size: Some(file_content.len()),
                                                content: Some(file_content),
                                            };

                                            // Try to recursively extract if this is also an archive
                                            if let Ok(Some(nested_attachments)) =
                                                attachment.decompress()
                                            {
                                                sub_attachments.extend(nested_attachments);
                                            } else {
                                                // If not an archive or extraction failed, add the file itself
                                                sub_attachments.push(attachment);
                                            }
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                eprintln!("Error processing tar entry: {}", e);
                                continue;
                            }
                        }
                    }
                }
                Err(e) => {
                    // Not a valid tar archive or error reading it
                    eprintln!(
                        "Error parsing as tar archive: {}, treating as single file",
                        e
                    );
                    // Fall back to single file handling
                    let file_name_without_zst = filename
                        .strip_suffix(".zst")
                        .or_else(|| filename.strip_suffix(".zstd"))
                        .unwrap_or(filename);

                    let nature = self.get_extension(file_name_without_zst).map(String::from);
                    let checksum = self.calculate_checksum(&decompressed_contents);

                    let attachment = Attachment {
                        name: Some(file_name_without_zst.to_string()),
                        uri: file_name_without_zst.to_string(),
                        checksum,
                        nature,
                        size: Some(decompressed_contents.len()),
                        content: Some(decompressed_contents),
                    };

                    // Check if the decompressed file is itself an archive (not tar, we already checked that)
                    if let Ok(Some(nested_attachments)) = attachment.decompress() {
                        sub_attachments.extend(nested_attachments);
                    } else {
                        sub_attachments.push(attachment);
                    }
                }
            }
        } else {
            // Handle as a single compressed file
            let file_name_without_zst = filename
                .strip_suffix(".zst")
                .or_else(|| filename.strip_suffix(".zstd"))
                .unwrap_or(filename);

            let nature = self.get_extension(file_name_without_zst).map(String::from);
            let checksum = self.calculate_checksum(&decompressed_contents);

            let attachment = Attachment {
                name: Some(file_name_without_zst.to_string()),
                uri: file_name_without_zst.to_string(),
                checksum,
                nature,
                size: Some(decompressed_contents.len()),
                content: Some(decompressed_contents),
            };

            // Check if the decompressed file is itself an archive
            if let Ok(Some(nested_attachments)) = attachment.decompress() {
                sub_attachments.extend(nested_attachments);
            } else {
                sub_attachments.push(attachment);
            }
        }

        Ok(Some(sub_attachments))
    }

    fn calculate_checksum(&self, contents: &[u8]) -> Option<String> {
        let mut hasher = Sha1::new();
        hasher.update(contents);
        Some(format!("{:x}", hasher.finalize()))
    }
}
