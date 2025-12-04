#!/usr/bin/env -S deno run -A

// Lightweight version that only outputs metadata, not full content
// to avoid overwhelming surveilr with large JSON payloads

try {
  console.log('{"event": "starting", "timestamp": "' + new Date().toISOString() + '"}');
  
  // Find markdown files but exclude the current directory to avoid conflicts
  const entries = await Array.fromAsync(Deno.readDir("."));
  const mdFiles = entries.filter((e) => 
    e.isFile && 
    e.name.endsWith(".md") && 
    !e.name.includes("test-") // exclude test files to reduce processing
  ).map((e) => e.name);
  
  console.log('{"event": "found_files", "count": ' + mdFiles.length + '}');
  
  // Process each file but only output metadata, not content
  for (const fileName of mdFiles.slice(0, 3)) { // limit to first 3 files
    try {
      const stat = await Deno.stat(fileName);
      const content = await Deno.readTextFile(fileName);
      
      // Output just metadata and first few lines
      const lines = content.split('\n');
      const record = {
        type: "markdown_metadata",
        file: fileName,
        size: stat.size,
        lines: lines.length,
        first_line: lines[0] || "",
        last_modified: stat.mtime?.toISOString(),
        timestamp: new Date().toISOString()
      };
      
      console.log(JSON.stringify(record));
      
    } catch (error) {
      console.log('{"event": "file_error", "file": "' + fileName + '", "error": "' + error.message + '"}');
    }
  }
  
  console.log('{"event": "completed"}');
  
} catch (error) {
  console.log('{"event": "fatal_error", "message": "' + error.message + '"}');
}