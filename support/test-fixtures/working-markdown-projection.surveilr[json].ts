#!/usr/bin/env -S deno run -A

// Working version that doesn't rely on external CLI imports
// Instead, it outputs the markdown content directly as JSONL

try {
  console.log('{"event": "starting", "timestamp": "' + new Date().toISOString() + '"}');
  
  // Find all markdown files in current directory
  const entries = await Array.fromAsync(Deno.readDir("."));
  const mdFiles = entries.filter((e) => e.isFile && e.name.endsWith(".md")).map((e) => e.name);
  
  console.log('{"event": "found_files", "count": ' + mdFiles.length + ', "files": ' + JSON.stringify(mdFiles) + '}');
  
  // Process each markdown file and output its content as JSONL
  for (const fileName of mdFiles) {
    try {
      const content = await Deno.readTextFile(fileName);
      
      // Output the file as a structured JSONL record
      const record = {
        type: "markdown_projection",
        file: fileName,
        content: content,
        size: content.length,
        lines: content.split('\n').length,
        timestamp: new Date().toISOString()
      };
      
      console.log(JSON.stringify(record));
      
    } catch (error) {
      console.log('{"event": "file_error", "file": "' + fileName + '", "error": "' + error.message + '"}');
    }
  }
  
  console.log('{"event": "completed", "processed": ' + mdFiles.length + '}');
  
} catch (error) {
  console.log('{"event": "fatal_error", "message": "' + error.message + '"}');
  Deno.exit(1);
}