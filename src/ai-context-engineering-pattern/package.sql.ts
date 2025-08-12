#!/usr/bin/env -S deno run --allow-read --allow-write --allow-env --allow-run --allow-sys
import * as cnb from "https://raw.githubusercontent.com/surveilr/www.surveilr.com/refs/heads/main/lib/std/notebook/code.ts";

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
 * AiContextSqlNotebook adds Code Notebook Cells which allow RSSDs to supply
 * AI LLM engines with surveilr prompts that explain how to use various
 * aspects of surveilr as technical documentation which can be used by LLMs.
 */
export class AiContextSqlNotebook extends cnb.TypicalCodeNotebook {
  constructor() {
    super("rssd-init");
  }

  @llmPromptCell()
  async "understand service schema"() {
    return await Deno.readTextFile("./ai-context-engineering-content/cli-args-prompts/prime.prompt.md");
  }
}

export async function SQL() {
  return await AiContextSqlNotebook.SQL(new AiContextSqlNotebook());
}

// this will be used by any callers who want to serve it as a CLI with SDTOUT
if (import.meta.main) {
  console.log((await SQL()).join("\n"));
}
