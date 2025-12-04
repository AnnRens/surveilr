#!/usr/bin/env -S deno run -A

// Simple test capturable executable that outputs JSONL
// This should be processed by surveilr as a capturable executable

console.log('{"test": "hello", "timestamp": "' + new Date().toISOString() + '"}');
console.log('{"test": "world", "counter": 1}');
console.log('{"test": "surveilr", "status": "working"}');