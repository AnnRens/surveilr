use std::{collections::HashMap, fs::canonicalize};

use crate::{
    resource_type::{
        capexec::CapturableExecutable, ArchiveResource, ArchiveType, CapturableExecResource, ContentResource, HtmlResource,
        ImageResource, JsonFormat, JsonResource, JsonableTextResource, JsonableTextSchema,
        MarkdownResource, MediaResource, MediaType, OfficeFileResource, OfficeFileType, PlainTextResource,
        SourceCodeInterpreter, SourceCodeResource, UniformResource, XSVResource, XmlResource,
        XmlSchema, XSV,
    },
    EncounterableResource, EncounterableResourceClass, EncounterableResourceFlags,
    EncounterableResourcePathClassifier, EncounterableResourceUriClassifier, EncounteredResource,
};

pub struct ResourcesCollection {
    pub encounterable: Vec<EncounterableResource>,
    pub classifier: EncounterableResourcePathClassifier,
    pub nature_aliases: Option<HashMap<String, String>>,
}

impl ResourcesCollection {
    pub fn new(
        encounterable: Vec<EncounterableResource>,
        classifier: &EncounterableResourcePathClassifier,
        nature_aliases: Option<HashMap<String, String>>,
    ) -> ResourcesCollection {
        ResourcesCollection {
            encounterable,
            classifier: classifier.clone(),
            nature_aliases: nature_aliases.clone(),
        }
    }

    // create a physical file system mapped via VFS, mainly for testing and experimental use
    pub fn from_vfs_physical_fs(
        fs_root_paths: &[String],
        classifier: &EncounterableResourcePathClassifier,
        nature_aliases: Option<HashMap<String, String>>,
    ) -> ResourcesCollection {
        let physical_fs = vfs::PhysicalFS::new("/");
        let vfs_fs_root = vfs::VfsPath::new(physical_fs);

        let vfs_iter = fs_root_paths
            .iter()
            .flat_map(move |physical_fs_root_path_orig| {
                let physical_fs_root_path: String;
                if let Ok(canonical) = canonicalize(physical_fs_root_path_orig.clone()) {
                    physical_fs_root_path = canonical.to_string_lossy().to_string();
                } else {
                    eprintln!(
                        "Error canonicalizing {physical_fs_root_path_orig}, trying original"
                    );
                    physical_fs_root_path = physical_fs_root_path_orig.to_string();
                }

                let path = vfs_fs_root.join(physical_fs_root_path).unwrap();
                path.walk_dir().unwrap().flatten()
            });

        ResourcesCollection::new(
            vfs_iter.map(EncounterableResource::Vfs).collect(),
            classifier,
            nature_aliases,
        )
    }

    // create a ignore::Walk instance which is a "smart" ignore because it honors .gitigore and .ignore
    // files in the walk path as well as the ignore and other directives passed in via options
    pub fn from_smart_ignore(
        fs_root_paths: &[String],
        classifier: &EncounterableResourcePathClassifier,
        nature_aliases: Option<HashMap<String, String>>,
        ignore_hidden: bool,
    ) -> ResourcesCollection {
        let vfs_iter = fs_root_paths.iter().flat_map(move |root_path| {
            let mut walk_builder = ignore::WalkBuilder::new(root_path);
            walk_builder.hidden(ignore_hidden);
            for cf in &classifier.smart_ignore_conf_files {
                walk_builder.add_custom_ignore_filename(cf);
            }
            walk_builder.build().flatten()
        });

        ResourcesCollection::new(
            vfs_iter.map(EncounterableResource::SmartIgnore).collect(),
            classifier,
            nature_aliases.clone(),
        )
    }

    // create a traditional walkdir::WalkDir which only ignore files based on file names rules passed in
    pub fn from_walk_dir(
        fs_root_paths: &[String],
        classifier: &EncounterableResourcePathClassifier,
        nature_aliases: &Option<HashMap<String, String>>,
    ) -> ResourcesCollection {
        let vfs_iter = fs_root_paths
            .iter()
            .flat_map(move |root_path| walkdir::WalkDir::new(root_path).into_iter().flatten());

        ResourcesCollection::new(
            vfs_iter.map(EncounterableResource::WalkDir).collect(),
            classifier,
            nature_aliases.clone(),
        )
    }

    pub fn from_tasks_lines(
        tasks: &[String],
        classifier: &EncounterableResourcePathClassifier,
        nature_aliases: &Option<HashMap<String, String>>,
    ) -> (Vec<String>, ResourcesCollection) {
        let encounterable: Vec<_> = tasks
            .iter()
            .filter(|line| !line.starts_with('#'))
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.to_owned())
            .collect();

        (
            encounterable.clone(),
            ResourcesCollection::new(
                encounterable
                    .iter()
                    .map(EncounterableResource::from_deno_task_shell_line)
                    .collect(),
                classifier,
                nature_aliases.clone(),
            ),
        )
    }

    pub fn ignored(&self) -> impl Iterator<Item = EncounteredResource<ContentResource>> + '_ {
        self.encountered()
            .filter(|er| matches!(er, EncounteredResource::Ignored(_, _)))
    }

    pub fn not_ignored(&self) -> impl Iterator<Item = EncounteredResource<ContentResource>> + '_ {
        self.encountered()
            .filter(|er| !matches!(er, EncounteredResource::Ignored(_, _)))
    }

    pub fn capturable_executables(&self) -> impl Iterator<Item = CapturableExecutable> + '_ {
        self.encountered().filter_map(|er| match er {
            EncounteredResource::CapturableExec(_, ce, _) => Some(ce),
            _ => None,
        })
    }

    pub fn encountered(&self) -> impl Iterator<Item = EncounteredResource<ContentResource>> + '_ {
        self.encounterable.iter().map(move |er| {
            let uri = er.uri();
            let mut ero = EncounterableResourceClass {
                nature: None,
                flags: EncounterableResourceFlags::empty(),
            };
            self.classifier.classify(&uri, &mut ero);
            er.encountered(&ero)
        })
    }

    pub fn uniform_resources(
        &self,
    ) -> impl Iterator<
        Item = anyhow::Result<UniformResource<ContentResource>, Box<dyn std::error::Error>>,
    > + '_ {
        self.encountered()
            .filter_map(move |er: EncounteredResource<ContentResource>| match er {
                EncounteredResource::Resource(resource, _) => {
                    match self.uniform_resource(resource) {
                        Ok(uniform_resource) => Some(Ok(*uniform_resource)),
                        Err(e) => Some(Err(e)), // error will be returned
                    }
                }
                EncounteredResource::CapturableExec(resource, executable, _) => Some(Ok(
                    UniformResource::CapturableExec(CapturableExecResource {
                        resource,
                        executable,
                    }),
                )),
                EncounteredResource::Ignored(_, _)
                | EncounteredResource::NotFile(_, _)
                | EncounteredResource::NotFound(_, _) => None, // these will be filtered via `filter_map`
            })
    }

    pub fn uniform_resource(
        &self,
        cr: ContentResource,
    ) -> Result<Box<UniformResource<ContentResource>>, Box<dyn std::error::Error>> {
        // Based on the nature of the resource, we determine the type of UniformResource
        if let Some(cr_nature) = &cr.nature {
            let candidate_nature = if let Some(aliases) = &self.nature_aliases {
                if let Some(alias) = aliases.get(cr_nature.as_str()) {
                    alias.as_str()
                } else {
                    cr_nature.as_str()
                }
            } else {
                cr_nature.as_str()
            };

            match candidate_nature {
                // Match different file extensions
                "html" | "text/html" => {
                    let html = HtmlResource {
                        resource: cr,
                        // TODO parse using
                        //      - https://github.com/y21/tl (performant but not spec compliant)
                        //      - https://github.com/cloudflare/lol-html (more performant, spec compliant)
                        //      - https://github.com/causal-agent/scraper or https://github.com/servo/html5ever directly
                        // create HTML parser presets which can go through all stored HTML, running selectors and putting them into tables?
                    };
                    Ok(Box::new(UniformResource::Html(html)))
                }
                "json" | "jsonc" | "application/json" => {
                    let format = match candidate_nature {
                        "json" | "application/json" => JsonFormat::Json,
                        "jsonc" => JsonFormat::JsonWithComments,
                        _ => JsonFormat::Unknown,
                    };
                    let json = JsonResource {
                        resource: cr,
                        format,
                    };
                    Ok(Box::new(UniformResource::Json(json)))
                }
                "jsonl" => {
                    // Handle JSONL files specially - if it has CONTENT_REPLACE_JSON_LINES flag,
                    // the insertion logic will handle line-by-line processing
                    let json = JsonResource {
                        resource: cr,
                        format: JsonFormat::Json,
                    };
                    Ok(Box::new(UniformResource::Json(json)))
                }
                "tap" | "toml" | "application/toml" | "yml" | "yaml" | "application/yaml" => {
                    let format = match candidate_nature {
                        "tap" => JsonableTextSchema::TestAnythingProtocol,
                        "toml" | "application/toml" => JsonableTextSchema::Toml,
                        "yml" | "yaml" | "application/yaml" => JsonableTextSchema::Yaml,
                        _ => JsonableTextSchema::Unknown,
                    };
                    let yaml = JsonableTextResource {
                        resource: cr,
                        schema: format,
                    };
                    Ok(Box::new(UniformResource::JsonableText(yaml)))
                }
                "js" | "rs" | "ts" | "puml" | "bat" | "sh" | "rb" | "py" | "ps1" | "php" | "java" => {
                    let interpreter = match candidate_nature {
                        "js" => SourceCodeInterpreter::JavaScript,
                        "puml" => SourceCodeInterpreter::PlantUml,
                        "rs" => SourceCodeInterpreter::Rust,
                        "ts" => SourceCodeInterpreter::TypeScript,
                        "bat" => SourceCodeInterpreter::Batch,
                        "sh" => SourceCodeInterpreter::Shell,
                        "rb" => SourceCodeInterpreter::Ruby,
                        "py" => SourceCodeInterpreter::Python,
                        "ps1" => SourceCodeInterpreter::PowerShell,
                        "php" => SourceCodeInterpreter::Php,
                        "java" => SourceCodeInterpreter::Java,
                        _ => SourceCodeInterpreter::Unknown,
                    };
                    let source_code = SourceCodeResource {
                        resource: cr,
                        interpreter,
                    };
                    Ok(Box::new(UniformResource::SourceCode(source_code)))
                }
                "md" | "mdx" | "text/markdown" => {
                    let markdown = MarkdownResource { resource: cr };
                    Ok(Box::new(UniformResource::Markdown(markdown)))
                }
                "txt" | "text/plain" => {
                    let plain_text = PlainTextResource { resource: cr };
                    Ok(Box::new(UniformResource::PlainText(plain_text)))
                }
                "png" | "gif" | "tiff" | "jpg" | "jpeg" => {
                    // TODO: need to implement `infer` crate auto-detection
                    let image = ImageResource { resource: cr };
                    Ok(Box::new(UniformResource::Image(image)))
                }
                "svg" | "image/svg+xml" | "xml" | "owl" | "text/xml" | "application/xml" | "tm7" => {
                    let schema = match candidate_nature {
                        "svg" | "image/svg+xml" => XmlSchema::Svg,
                        "xml" | "owl" | "text/xml" | "application/xml" | "tm7" => XmlSchema::Unknown,
                        _ => XmlSchema::Unknown,
                    };
                    let xml = XmlResource {
                        resource: cr,
                        schema,
                    };
                    Ok(Box::new(UniformResource::Xml(xml)))
                }
                "csv" | "tsv" | "psv" | "ssv" => {
                    let delimeter = XSV::from(candidate_nature.to_string());
                    let xsv = XSVResource {
                        resource: cr,
                        delimeter,
                    };
                    Ok(Box::new(UniformResource::Xsv(xsv)))
                }
                "pdf" | "docx" | "doc" | "xlsx" | "xls" | "ods" | "ppt" | "pptx" => {
                    let file_type = OfficeFileType::from(candidate_nature.to_string());
                    let file = OfficeFileResource {
                        resource: cr,
                        file_type,
                    };
                    Ok(Box::new(UniformResource::OfficeFile(file)))
                }
                "zip" => {
                    // Handle ZIP files as binary archives
                    let archive = ArchiveResource {
                        resource: cr,
                        archive_type: ArchiveType::Zip,
                    };
                    Ok(Box::new(UniformResource::Archive(archive)))
                }
                "mp3" | "mp4" | "wav" | "flac" | "aac" | "ogg" | "avi" | "mov" | "wmv" | "flv" | "mkv" => {
                    // Handle media files
                    let media_type = MediaType::from(candidate_nature.to_string());
                    let media = MediaResource {
                        resource: cr,
                        media_type,
                    };
                    Ok(Box::new(UniformResource::Media(media)))
                }
                _ => {
                    // Provide better diagnostics for unsupported file types
                    let diagnostic_msg = format!(
                        "Unsupported file type '{}'. This file extension is not currently supported for content processing. The file will be recorded but content may not be extracted.",
                        candidate_nature
                    );
                    Ok(Box::new(UniformResource::Unknown(cr, Some(diagnostic_msg))))
                }
            }
        } else {
            Err(format!(
                "Unable to obtain nature for {} from supplied resource",
                cr.uri
            )
            .into())
        }
    }
}
