#!/usr/bin/env -S deno run --allow-read --allow-write --allow-env --allow-run --allow-sys
import * as cnb from "https://raw.githubusercontent.com/surveilr/www.surveilr.com/refs/heads/main/lib/std/notebook/code.ts";
import { Command } from "https://deno.land/x/cliffy@v0.25.7/command/mod.ts";
import { walk } from "https://deno.land/std@0.208.0/fs/walk.ts";
import { relative, basename, extname } from "https://deno.land/std@0.208.0/path/mod.ts";

/**
 * Decorator function for AI LLM prompt cells
 */
export function llmPromptCell(
  init?: Partial<cnb.CodeNotebookKernelCellRecord<"AI LLM Prompt">>,
) {
  return cnb.kernelCell<"AI LLM Prompt", cnb.TypicalCodeNotebook>(
    "AI LLM Prompt",
    init,
    {
      code_notebook_kernel_id: "AI LLM Prompt",
      kernel_name: "Generative AI Large Language Model Prompt",
      mime_type: "text/plain",
      file_extn: ".llm-prompt.txt",
    },
  );
}

/**
 * Interface for AI context file metadata
 */
interface AiContextFile {
  path: string;
  relativePath: string;
  content: string;
  size: number;
  lastModified: Date;
}

/**
 * AiContextSqlNotebook dynamically creates Code Notebook Cells from all markdown files
 * found in the specified ai-context-engineering directories.
 */
export class AiContextSqlNotebook extends cnb.TypicalCodeNotebook {
  private aiContextFiles: AiContextFile[] = [];

  constructor(aiContextSources: string[] = []) {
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
          exts: [".md"],
          skip: [/node_modules/, /\.git/, /target/, /dist/]
        })) {
          try {
            const content = await Deno.readTextFile(entry.path);
            const stat = await Deno.stat(entry.path);
            const relativePath = relative(source, entry.path);
            
            files.push({
              path: entry.path,
              relativePath,
              content,
              size: stat.size,
              lastModified: stat.mtime || new Date(),
            });
            
            console.error(`  ✅ Found: ${relativePath} (${stat.size} bytes)`);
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
   * Generate a safe cell name from file path
   */
  private generateCellName(relativePath: string): string {
    return relativePath
      .replace(/[^a-zA-Z0-9_\-\/]/g, "_")
      .replace(/\.md$/, "")
      .replace(/\//g, "_")
      .replace(/_+/g, "_")
      .replace(/^_|_$/g, "");
  }

  /**
   * Dynamically create notebook cells for each AI context file
   */
  async createAiContextCells(): Promise<void> {
    await this.collectAiContextFiles();
    
    for (const file of this.aiContextFiles) {
      const cellName = this.generateCellName(file.relativePath);
      const methodName = `ai_context_${cellName}`;
      
      // Dynamically add method to the class with metadata
      (this as any)[methodName] = async () => {
        return file.content;
      };
      
      // Add metadata about the source file as a comment in the method
      const originalMethod = (this as any)[methodName];
      (this as any)[methodName] = async function() {
        // AI Context from ${file.relativePath} (${file.size} bytes, modified: ${file.lastModified.toISOString()})
        // Source: ${file.path}
        return originalMethod.call(this);
      };
      
      // Apply the llmPromptCell decorator manually
      const descriptor = {
        value: (this as any)[methodName],
        writable: true,
        enumerable: true,
        configurable: true
      };
      
      Object.defineProperty(this, methodName, descriptor);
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
    const path = "./ai-context-engineering/40-schema-explanation/overview/surveilr_core_schema.md";
    
    try {
      return await Deno.readTextFile(path);
    } catch (error) {
      throw new Error(`Could not find core schema prompt at: ${path}. Error: ${error instanceof Error ? error.message : String(error)}`);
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

export async function SQL(aiContextSources: string[] = []): Promise<string[]> {
  const notebook = new AiContextSqlNotebook(aiContextSources);
  
  // Collect and create cells for all AI context files
  if (aiContextSources.length > 0) {
    await notebook.createAiContextCells();
  }
  
  return await AiContextSqlNotebook.SQL(notebook);
}

/**
 * CLI command setup using Cliffy
 */
async function main() {
  const { options } = await new Command()
    .name("ai-context-packager")
    .version("1.0.0")
    .description("Generate SQL statements for AI context engineering documentation")
    .option("-s, --aictx-src <path:string>", "AI context source directory (can be specified multiple times)", {
      collect: true,
      default: ["./ai-context-engineering"]
    })
    .option("--pattern <pattern:string>", "File pattern to match", {
      default: "*.md"
    })
    .option("--verbose", "Enable verbose output")
    .parse(Deno.args);

  if (options.verbose) {
    console.error(`🚀 AI Context Packager starting...`);
    console.error(`📂 Source directories: ${options.aictxSrc?.join(", ")}`);
    console.error(`🔍 File pattern: ${options.pattern}`);
  }

  try {
    const sql = await SQL(options.aictxSrc as string[] || ["./ai-context-engineering"]);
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
