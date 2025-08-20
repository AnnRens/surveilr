#!/usr/bin/env -S deno run --allow-read --allow-write --allow-env --allow-run --allow-sys
import * as cnb from "https://raw.githubusercontent.com/surveilr/www.surveilr.com/refs/heads/main/lib/std/notebook/code.ts";
import { Command } from "https://deno.land/x/cliffy@v0.25.7/command/mod.ts";
import { walk } from "https://deno.land/std@0.208.0/fs/walk.ts";
import { relative } from "https://deno.land/std@0.208.0/path/mod.ts";
import { parse as parseYaml } from "https://deno.land/std@0.208.0/yaml/mod.ts";


const CONFIG = {
  // Default directories and paths
  DEFAULT_AI_CONTEXT_DIR: "./ai-context-engineering",
  CORE_SCHEMA_PATH: "40-schema-explanation/overview/surveilr_core_schema.md",
  
  // File processing settings
  FILE_EXTENSIONS: [".md"] as string[],
  SKIP_PATTERNS: [/node_modules/, /\.git/, /target/, /dist/] as RegExp[],
  DEFAULT_FILE_PATTERN: "*.md",
  
  // Notebook settings
  KERNEL_ID: "AI LLM Prompt",
  KERNEL_NAME: "Generative AI Large Language Model Prompt",
  NOTEBOOK_NAME: "ai-context-engineering",
  MIME_TYPE: "text/plain",
  FILE_EXTENSION: ".llm-prompt.txt",
  
  // Content limits (to avoid token limits)
  MAX_CONTENT_LENGTH: 1000,
  MAX_SUMMARY_LENGTH: 1500,
  
  // CLI settings
  CLI_NAME: "ai-context-packager",
  CLI_VERSION: "1.0.0",
  CLI_DESCRIPTION: "Generate SQL statements for AI context engineering documentation",
};

/**
 * Decorator function for AI LLM prompt cells
 */
export function llmPromptCell(
  init?: Partial<cnb.CodeNotebookKernelCellRecord<typeof CONFIG.KERNEL_ID>>,
) {
  return cnb.kernelCell<typeof CONFIG.KERNEL_ID, cnb.TypicalCodeNotebook>(
    CONFIG.KERNEL_ID,
    init,
    {
      code_notebook_kernel_id: CONFIG.KERNEL_ID,
      kernel_name: CONFIG.KERNEL_NAME,
      mime_type: CONFIG.MIME_TYPE,
      file_extn: CONFIG.FILE_EXTENSION,
    },
  );
}

/**
 * Interface for AI context file metadata with frontmatter parsing
 */
interface AiContextFile {
  path: string;
  relativePath: string;
  content: string;
  frontmatter: string | null;
  mainContent: string;
  size: number;
  lastModified: Date;
}

/**
 * AiContextSqlNotebook dynamically creates Code Notebook Cells from all markdown files
 * found in the specified ai-context-engineering directories.
 */
export class AiContextSqlNotebook extends cnb.TypicalCodeNotebook {
  private aiContextFiles: AiContextFile[] = [];

  constructor(aiContextSources: string[] = [CONFIG.DEFAULT_AI_CONTEXT_DIR]) {
    super("rssd-init");
    this.aiContextSources = aiContextSources;
  }

  private aiContextSources: string[];

  /**
   * Walk through all AI context source directories and collect markdown files
   */
  async collectAiContextFiles(): Promise<AiContextFile[]> {
    const files: AiContextFile[] = [];
    
    for (const source of this.aiContextSources) {
      try {
        console.error(`📁 Walking directory: ${source}`);
        
        for await (const entry of walk(source, {
          includeDirs: false,
          exts: CONFIG.FILE_EXTENSIONS,
          skip: CONFIG.SKIP_PATTERNS
        })) {
          try {
            const content = await Deno.readTextFile(entry.path);
            const stat = await Deno.stat(entry.path);
            const relativePath = relative(source, entry.path);
            
            // Parse frontmatter and content
            const { frontmatter, mainContent } = this.parseFrontmatter(content);
            
            files.push({
              path: entry.path,
              relativePath,
              content,
              frontmatter,
              mainContent,
              size: stat.size,
              lastModified: stat.mtime || new Date(),
            });
            
            console.error(`  ✅ Found: ${relativePath} (${stat.size} bytes)${frontmatter ? ' [with frontmatter]' : ''}`);
          } catch (error) {
            console.error(`  ❌ Error reading ${entry.path}: ${error instanceof Error ? error.message : String(error)}`);
          }
        }
      } catch (error) {
        console.error(`❌ Error walking directory ${source}: ${error instanceof Error ? error.message : String(error)}`);
      }
    }
    
    console.error(`📊 Total AI context files found: ${files.length}`);
    this.aiContextFiles = files;
    return files;
  }

  /**
   * Parse frontmatter from markdown content and convert YAML to JSON
   */
  private parseFrontmatter(content: string): { frontmatter: string | null, mainContent: string } {
    const frontmatterRegex = /^---\s*\n([\s\S]*?)\n---\s*\n([\s\S]*)$/;
    const match = content.match(frontmatterRegex);
    
    if (match) {
      const yamlContent = match[1].trim();
      
      try {
        // Use Deno's standard YAML parser
        const yamlObject = parseYaml(yamlContent) as Record<string, any>;
        
        return {
          frontmatter: JSON.stringify(yamlObject),
          mainContent: match[2].trim()
        };
      } catch (error) {
        console.error(`Failed to parse YAML frontmatter: ${error}. Using fallback.`);
        // Fallback: wrap YAML as a JSON string
        return {
          frontmatter: JSON.stringify({ yaml_content: yamlContent }),
          mainContent: match[2].trim()
        };
      }
    }
    
    return {
      frontmatter: null,
      mainContent: content.trim()
    };
  }

  /**
   * Generate cell name from file path (use relative path as cell name)
   */
  private generateCellName(relativePath: string): string {
    return relativePath.replace(/\.md$/, "");
  }

  /**
   * Dynamically create notebook cells for each AI context file
   */
  async createAiContextCells(): Promise<void> {
    await this.collectAiContextFiles();
    
    for (const file of this.aiContextFiles) {
      const cellName = this.generateCellName(file.relativePath); // e.g., "00-overview/glossary"
      const methodName = `${cellName.replace(/[^a-zA-Z0-9_]/g, "_")}_cell`;
      
      // Create method that returns main content (without frontmatter)  
      (this as any)[methodName] = () => {
        return file.mainContent;
      };
      
      // Store metadata for cell generation
      (this as any)[methodName]._surveilrCell = {
        cell_name: cellName, // Use file path as cell name  
        notebook_name: CONFIG.NOTEBOOK_NAME,
        description: `AI Context from ${file.relativePath} (${file.size} bytes)`,
        cell_governance: file.frontmatter, // Store frontmatter in governance
      };
      
      console.error(`  🔧 Created cell method: ${methodName} -> ${cellName}`);
    }
  }

  /**
   * Legacy method for backward compatibility
   */
  @llmPromptCell({
    description: "Core service schema understanding prompt"
  })
  async "understand service schema"() {
    // Read from the new AI-native structure
    const basePath = this.aiContextSources[0] || CONFIG.DEFAULT_AI_CONTEXT_DIR;
    const fullPath = `${basePath}/${CONFIG.CORE_SCHEMA_PATH}`;
    
    try {
      return await Deno.readTextFile(fullPath);
    } catch (error) {
      throw new Error(`Could not find core schema prompt at: ${fullPath}. Error: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  /**
   * Generate summary of all AI context files
   */
  @llmPromptCell({
    description: "Summary of all AI context documentation files"
  })
  async "ai_context_summary"() {
    const summary = {
      total_files: this.aiContextFiles.length,
      sources: this.aiContextSources,
      files_by_directory: {} as Record<string, number>,
      total_size: 0,
      file_details: [] as Array<{
        path: string;
        size: number;
        last_modified: string;
      }>
    };

    for (const file of this.aiContextFiles) {
      const dir = file.relativePath.split('/')[0] || 'root';
      summary.files_by_directory[dir] = (summary.files_by_directory[dir] || 0) + 1;
      summary.total_size += file.size;
      summary.file_details.push({
        path: file.relativePath,
        size: file.size,
        last_modified: file.lastModified.toISOString()
      });
    }

    return `# AI Context Engineering Documentation Summary

## Overview
- **Total Files**: ${summary.total_files}
- **Total Size**: ${(summary.total_size / 1024).toFixed(2)} KB
- **Source Directories**: ${summary.sources.join(", ")}

## Files by Directory
${Object.entries(summary.files_by_directory)
  .map(([dir, count]) => `- **${dir}**: ${count} files`)
  .join("\n")}

## All Files
${summary.file_details
  .map(f => `- \`${f.path}\` (${f.size} bytes, ${f.last_modified})`)
  .join("\n")}

This summary includes all markdown documentation files found in the AI context engineering directories, providing comprehensive coverage of Surveilr's capabilities, schema documentation, and implementation patterns.
`;
  }
}

export async function SQL(aiContextSources: string[] = [CONFIG.DEFAULT_AI_CONTEXT_DIR]): Promise<string[]> {
  const notebook = new AiContextSqlNotebook(aiContextSources);
  
  // Collect and create cells for all AI context files
  await notebook.createAiContextCells();
  
  // Use custom SQL generation instead of default
  return await generateCustomSQL(notebook);
}

async function generateCustomSQL(notebook: AiContextSqlNotebook): Promise<string[]> {
  const sqlStatements: string[] = [];
  
  // Create session state table
  sqlStatements.push(`CREATE TEMP TABLE IF NOT EXISTS "session_state_ephemeral" ("key" TEXT PRIMARY KEY NOT NULL, "value" TEXT NOT NULL);`);
  
  // Insert kernel
  sqlStatements.push(`INSERT INTO "code_notebook_kernel" ("code_notebook_kernel_id", "kernel_name", "description", "mime_type", "file_extn", "elaboration", "governance", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('${CONFIG.KERNEL_ID}', '${CONFIG.KERNEL_NAME}', NULL, '${CONFIG.MIME_TYPE}', '${CONFIG.FILE_EXTENSION}', NULL, NULL, (CURRENT_TIMESTAMP), (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'), NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  code_notebook_kernel_id = COALESCE(EXCLUDED.code_notebook_kernel_id, code_notebook_kernel_id), kernel_name = COALESCE(EXCLUDED.kernel_name, kernel_name), description = COALESCE(EXCLUDED.description, description), mime_type = COALESCE(EXCLUDED.mime_type, mime_type), file_extn = COALESCE(EXCLUDED.file_extn, file_extn), governance = COALESCE(EXCLUDED.governance, governance), elaboration = COALESCE(EXCLUDED.elaboration, elaboration), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');`);

  // Get all dynamically created cell methods
  const methodNames = Object.getOwnPropertyNames(notebook)
    .filter(name => name.endsWith('_cell') && typeof (notebook as any)[name] === 'function');

  console.error(`📝 Found ${methodNames.length} cell methods to process`);

  for (const methodName of methodNames) {
    const method = (notebook as any)[methodName];
    const metadata = method._surveilrCell;
    
    if (metadata) {
      const content = method();
      
      // Generate hash for content
      const encoder = new TextEncoder();
      const data = encoder.encode(content);
      const hashBuffer = await crypto.subtle.digest('SHA-256', data);
      const hashArray = Array.from(new Uint8Array(hashBuffer));
      const contentHash = hashArray.map(b => b.toString(16).padStart(2, '0')).join('');
      
      // Generate unique ID
      const cellId = crypto.randomUUID();
      
      // Escape single quotes in content and governance
      const escapedContent = content.replace(/'/g, "''");
      const escapedGovernance = metadata.cell_governance ? metadata.cell_governance.replace(/'/g, "''") : null;
      
      console.error(`📄 Processing cell: ${metadata.cell_name}`);
      
      // Generate INSERT statement with custom metadata
      sqlStatements.push(`INSERT INTO "code_notebook_cell" ("code_notebook_cell_id", "notebook_kernel_id", "notebook_name", "cell_name", "cell_governance", "interpretable_code", "interpretable_code_hash", "description", "arguments", "created_at", "created_by", "updated_at", "updated_by", "deleted_at", "deleted_by", "activity_log") VALUES ('${cellId}', '${CONFIG.KERNEL_ID}', '${metadata.notebook_name}', '${metadata.cell_name}', ${escapedGovernance ? `'${escapedGovernance}'` : 'NULL'}, '${escapedContent}', '${contentHash}', '${metadata.description}', NULL, (CURRENT_TIMESTAMP), (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user'), NULL, NULL, NULL, NULL, NULL) ON CONFLICT DO UPDATE SET  description = COALESCE(EXCLUDED.description, description), cell_governance = COALESCE(EXCLUDED.cell_governance, cell_governance), interpretable_code = COALESCE(EXCLUDED.interpretable_code, interpretable_code), "updated_at" = CURRENT_TIMESTAMP, "updated_by" = (SELECT "value" FROM "session_state_ephemeral" WHERE "key" = 'current_user');`);
    }
  }

  console.error(`✅ Generated ${sqlStatements.length} SQL statements`);
  return sqlStatements;
}

/**
 * CLI command setup using Cliffy
 */
async function main() {
  const { options } = await new Command()
    .name(CONFIG.CLI_NAME)
    .version(CONFIG.CLI_VERSION)
    .description(CONFIG.CLI_DESCRIPTION)
    .option("-s, --aictx-src <path:string>", "AI context source directory (can be specified multiple times)", {
      collect: true,
      default: [CONFIG.DEFAULT_AI_CONTEXT_DIR]
    })
    .option("--pattern <pattern:string>", "File pattern to match", {
      default: CONFIG.DEFAULT_FILE_PATTERN
    })
    .option("--verbose", "Enable verbose output")
    .parse(Deno.args);

  if (options.verbose) {
    console.error(`🚀 ${CONFIG.CLI_NAME} starting...`);
    console.error(`📂 Source directories: ${options.aictxSrc?.join(", ")}`);
    console.error(`🔍 File pattern: ${options.pattern}`);
  }

  try {
    const sql = await SQL(options.aictxSrc as string[] || [CONFIG.DEFAULT_AI_CONTEXT_DIR]);
    console.log(sql.join("\n"));
    
    if (options.verbose) {
      console.error(`✅ Successfully generated SQL with ${sql.length} statements`);
    }
  } catch (error) {
    console.error(`❌ Error: ${error instanceof Error ? error.message : String(error)}`);
    Deno.exit(1);
  }
}

// Run CLI if this is the main module
if (import.meta.main) {
  await main();
}
