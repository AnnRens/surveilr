# Resource Module

The `resource` module provides the core abstractions for handling different types of resources within the Resource Surveillance (`surveilr`) system. It defines how resources are identified, classified, and processed through a sophisticated type system and extensible architecture.

## Overview

This module implements several key functionalities:

1. **Uniform Resource Identification** - Consistent approach to identifying resources
2. **Resource Classification** - System for categorizing resources based on content and metadata
3. **Content Extraction** - Methods for extracting and processing resource content
4. **Resource Type Handling** - Specialized processing for different resource types
5. **Path Management** - Tools for path matching, transformation, and metadata extraction

## Architecture

The resource module uses a hierarchical architecture with several key layers:

### Resource Classification Hierarchy

The module implements a hierarchical classification system using bitflags:

```
EncounterableResourceFlags
    ↓ (inherits from)
EncounteredResourceFlags
    ↓ (inherits from)
ContentResourceFlags
```

Each level adds additional flags and capabilities:

- **EncounterableResourceFlags**: Base flags for resource identification, including `CONTENT_ACQUIRABLE`, `IGNORE_RESOURCE`, `CAPTURABLE_EXECUTABLE`, and `CAPTURABLE_SQL`.
- **EncounteredResourceFlags**: Adds file system specific flags like `IS_FILE`, `IS_DIRECTORY`, and `IS_SYMLINK`.
- **ContentResourceFlags**: Builds on the previous levels for content-specific operations.

### Resource Lifecycle

Resources move through a state machine:

1. **Encounterable**: A potential resource that can be discovered (file, URL, etc.)
2. **Encountered**: A resource that has been located but not yet processed
3. **Content Resource**: A processed resource with extracted content and metadata

## Core Components

### ResourcePathRules and Classification

The system uses regex-based rules to classify resources:

```rust
pub struct PersistableFlaggableRegEx {
    pub regex: String,          
    pub flags: String,          
    pub nature: Option<String>, 
}

pub struct EncounterableResourcePathRules {
    pub flaggables: Vec<PersistableFlaggableRegEx>,
    pub rewrite_nature_regexs: Vec<ResourcePathRewriteRule>,
    pub smart_ignore_conf_files: Vec<String>,
}
```

These rules determine:
- Which resources to process (`CONTENT_ACQUIRABLE`)
- Which resources to ignore (`IGNORE_RESOURCE`)
- Which resources are executable (`CAPTURABLE_EXECUTABLE`)
- How to identify the resource's nature (content type)

Default rules include:
- Ignoring paths like `.git` and `node_modules`
- Acquiring content from common file types (`.md`, `.json`, etc.)
- Identifying executable scripts with specific patterns

### Resource Type System

The module implements a rich type system for different resource types:

```rust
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
    Xsv(XsvResource<Resource>),
    OfficeFile(OfficeFileResource<Resource>),
    Unknown(Resource, String),
}
```

Each specialized type provides specific functionality for that resource kind:

- **CapturableExec**: Executable resources that can be run to generate content
- **Json/JsonableText**: JSON resources with parsing and schema validation
- **Xml**: XML resources with transformation capabilities
- **Markdown**: Markdown content with frontmatter extraction
- **SourceCode**: Code files with language-specific processing

### Content Suppliers

The module uses content suppliers to lazily extract content from resources:

```rust
pub type BinaryContentSupplier = 
    Box<dyn Fn() -> Result<Box<dyn BinaryContent>, Box<dyn Error>>>;

pub type TextContentSupplier = 
    Box<dyn Fn() -> Result<Box<dyn TextContent>, Box<dyn Error>>>;

pub struct EncounteredResourceContentSuppliers {
    pub text: Option<TextContentSupplier>,
    pub binary: Option<BinaryContentSupplier>,
}
```

Key features:
- Lazy loading - Content is only extracted when needed
- Multiple formats - Text and binary content handlers
- Error handling - Content extraction can safely fail
- Hashing - Content is automatically hashed for identification

### Path Management

The module provides sophisticated path handling:

```rust
pub struct ResourcePathRewriteRule {
    pub regex: Regex,
    pub replace: String,
}

// Helper function for extracting path components
pub fn extract_path_info(
    root_path: &Path,
    root_path_entry: &Path,
) -> Option<(PathBuf, PathBuf, PathBuf, String, Option<String>)>
```

This allows for:
- Rewriting paths based on patterns
- Normalizing file extensions
- Extracting path components and metadata

## Key Traits and Interfaces

### Content Interfaces

```rust
pub trait BinaryContent {
    fn content_digest_hash(&self) -> &str;
    fn content_binary(&self) -> &Vec<u8>;
}

pub trait TextContent {
    fn content_digest_hash(&self) -> &str;
    fn content_text(&self) -> &str;
    fn frontmatter(&self) -> FrontmatterComponents;
}
```

### Resource Classification

```rust
pub trait EncounterableResourceUriClassifier {
    fn classify(&self, uri: &str, class: &mut EncounterableResourceClass) -> bool;
}

pub trait UniformResourceSupplier<Resource> {
    fn uniform_resource(
        &self,
        rs: Resource,
    ) -> Result<Box<UniformResource<Resource>>, Box<dyn Error>>;
}
```

### Shell and Execution

```rust
pub trait ShellExecutive {
    fn execute(&self, std_in: ShellStdIn) -> anyhow::Result<ShellResult>;
}
```

## Technical Implementation Details

### Resource Classification Algorithm

The resource classification process works as follows:

1. **Path Rewriting**: First, the system checks if the path needs to be rewritten using `rewrite_path_regexs`. If a match is found, the path is rewritten and classification starts again with the new path.

2. **Flag Application**: Next, the system iterates through all `flaggables` (regex patterns with associated flags):
   - If the pattern has a nature of `?P<nature>`, it extracts the nature from a named capture group
   - If the pattern has a different nature value, it uses that value directly
   - If no nature is specified, it just applies the flags

3. **Flag Inheritance**: The system automatically handles flag inheritance through the bitflag hierarchy

### Content Extraction

Content extraction is implemented using closures for lazy evaluation:

```rust
// Example implementation for text content extraction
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
```

Key aspects:
- Content is only loaded when the closure is invoked
- Hashing is done as part of content extraction
- Strong error handling is used throughout

### Resource Type Determination

The system uses a combination of factors to determine a resource's type:

1. **Extension**: File extension is the primary indicator
2. **Path Patterns**: Special path patterns can override extension-based detection
3. **Content Inspection**: For some formats, content is inspected to determine the exact type
4. **Explicit Nature**: Classification rules can explicitly set the nature

### Executable Resources

Executable resources have special handling:

```rust
pub struct CapturableExecutable {
    pub executable_path: String,
    pub args: Vec<String>,
    pub stdin: Option<String>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub execution_status: Option<i32>,
    pub capturable_sql: bool,
}
```

Key features:
- Can execute with provided stdin
- Captures stdout, stderr, and exit status
- Can generate SQL for execution (when `capturable_sql` is true)
- Can be invoked through shell or directly

## Usage Examples

### Resource Classification

```rust
use resource::{EncounterableResourceClass, EncounterableResourceFlags};
use resource::EncounterableResourcePathClassifier;

// Create a classifier with default rules
let classifier = EncounterableResourcePathClassifier::default();

// Create a class to store the classification result
let mut class = EncounterableResourceClass {
    flags: EncounterableResourceFlags::empty(),
    nature: None,
};

// Classify a path
let is_match = classifier.classify("path/to/document.md", &mut class);

if is_match {
    println!("Resource flags: {:?}", class.flags);
    println!("Resource nature: {:?}", class.nature);
    
    // Check for specific characteristics
    if class.flags.contains(EncounterableResourceFlags::CONTENT_ACQUIRABLE) {
        println!("Content can be acquired");
    }
}
```

### Working with Content Resources

```rust
use resource::resource_type::ContentResource;
use anyhow::Result;

fn process_content_resource(resource: &ContentResource) -> Result<()> {
    // Get the resource details
    println!("URI: {}", resource.uri);
    println!("Nature: {:?}", resource.nature);
    
    // Extract text content if available
    if let Some(text_supplier) = &resource.content_text_supplier {
        let text_content = text_supplier()?;
        println!("Content hash: {}", text_content.content_digest_hash());
        println!("Content text: {}", text_content.content_text());
        
        // Process frontmatter if available
        let (fm_nature, fm_title, fm_obj, _) = text_content.frontmatter();
        println!("Frontmatter nature: {:?}", fm_nature);
        println!("Frontmatter title: {:?}", fm_title);
    }
    
    // Extract binary content if available
    if let Some(binary_supplier) = &resource.content_binary_supplier {
        let binary_content = binary_supplier()?;
        println!("Binary hash: {}", binary_content.content_digest_hash());
        println!("Binary size: {}", binary_content.content_binary().len());
    }
    
    Ok(())
}
```

### Custom Resource Path Rules

```rust
use resource::{PersistableFlaggableRegEx, EncounterableResourcePathRules, ResourcePathRewriteRule};
use regex::Regex;

// Create custom resource path rules
let mut custom_rules = EncounterableResourcePathRules::default();

// Add a rule to ignore backup files
custom_rules.flaggables.push(PersistableFlaggableRegEx {
    regex: r"~$".to_string(),
    flags: "IGNORE_RESOURCE".to_string(),
    nature: None,
});

// Add a rule to identify Python files
custom_rules.flaggables.push(PersistableFlaggableRegEx {
    regex: r"\.py$".to_string(),
    flags: "CONTENT_ACQUIRABLE".to_string(),
    nature: Some("python".to_string()),
});

// Add a rule to rewrite Jupyter notebook extensions
custom_rules.rewrite_nature_regexs.push(ResourcePathRewriteRule {
    regex: Regex::new(r"\.ipynb$").unwrap(),
    replace: ".json".to_string(),
});
```

## Integration with Other Modules

The resource module integrates with:

- **common**: Uses device information, helper functions, and formatting utilities
- **resource_serde**: Provides resource abstractions for serialization
- **resource_imap**: Extends resource concepts for email resources
- **resource_plm**: Applies resource patterns to PLM data


## Development & Extension

### Adding a New Resource Type

```rust
// 1. Define the resource type
pub struct NewResource<Resource> {
    pub resource: Resource,
    pub special_field: String,
}

// 2. Add it to the UniformResource enum
pub enum UniformResource<Resource> {
    // Existing types...
    NewType(NewResource<Resource>),
}

// 3. Implement trait methods
impl NewResource<ContentResource> {
    pub fn process_special(&self) -> Result<String, anyhow::Error> {
        // Custom processing logic
    }
}

// 4. Update the UriNatureSupplier implementation
impl UriNatureSupplier<ContentResource> for UniformResource<ContentResource> {
    fn uri(&self) -> &String {
        match self {
            // Existing cases...
            UniformResource::NewType(new_type) => &new_type.resource.uri,
        }
    }
    
    fn nature(&self) -> &Option<String> {
        match self {
            // Existing cases...
            UniformResource::NewType(new_type) => &new_type.resource.nature,
        }
    }
}
```
