#!/usr/bin/env -S deno run -A

// Test to isolate the CLI import and usage issue

try {
  console.log('{"event": "starting", "timestamp": "' + new Date().toISOString() + '"}');
  
  // First test: try to import the CLI
  console.log('{"event": "importing_cli"}');
  
  // Check if the CLI file exists first
  try {
    const cliPath = "../../../lib/axiom/text-ui/cli.ts";
    await Deno.stat(cliPath);
    console.log('{"event": "cli_file_exists", "path": "' + cliPath + '"}');
  } catch {
    console.log('{"event": "cli_file_not_found", "path": "../../../lib/axiom/text-ui/cli.ts"}');
    Deno.exit(1);
  }
  
  // Try the import
  const { CLI } = await import("../../../lib/axiom/text-ui/cli.ts");
  console.log('{"event": "cli_imported_successfully"}');
  
  // Try creating CLI instance
  const cli = new CLI();
  console.log('{"event": "cli_instance_created"}');
  
  // Try a simple command that shouldn't hang
  console.log('{"event": "testing_cli_help"}');
  await cli.run(["--help"]);
  
  console.log('{"event": "cli_help_completed"}');
  
} catch (error) {
  console.log('{"event": "error", "message": "' + error.message + '", "stack": "' + (error.stack || "").replace(/"/g, '\\"') + '"}');
}