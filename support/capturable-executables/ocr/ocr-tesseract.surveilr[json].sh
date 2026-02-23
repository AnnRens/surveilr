#!/bin/bash
# Simple OCR Capturable Executable using Tesseract CLI
#
# This script performs OCR on image files and scanned PDFs using Tesseract,
# outputting JSON that surveilr can capture and store in the RSSD.
#
# Usage:
#   ./ocr-tesseract.surveilr[json].sh <image-or-pdf-file>
#   Or set OCR_FILE_PATH environment variable in .env
#
# Environment Variables:
#   OCR_FILE_PATH - Path to the image or PDF file to process
#
# Requirements:
#   - tesseract-ocr installed (apt install tesseract-ocr or brew install tesseract)
#   - jq for JSON formatting (optional but recommended)
#
# Output: JSON with OCR text, confidence, and metadata

set -euo pipefail

# Get file path from environment variable or command line argument
FILE="${OCR_FILE_PATH:-${1:-}}"

# Validate input
if [ -z "$FILE" ]; then
    echo "{\"error\": \"Usage: $0 <file> or set OCR_FILE_PATH environment variable\", \"success\": false}" >&2
    exit 1
fi

if [ ! -f "$FILE" ]; then
    echo "{\"error\": \"File not found: $FILE\", \"success\": false}" >&2
    exit 1
fi

# Check if tesseract is installed
if ! command -v tesseract &> /dev/null; then
    echo "{\"error\": \"Tesseract not installed. Install with: apt install tesseract-ocr\", \"success\": false}" >&2
    exit 1
fi

# Get file metadata
FILE_SIZE=$(stat -f%z "$FILE" 2>/dev/null || stat -c%s "$FILE" 2>/dev/null)
FILE_HASH=$(sha256sum "$FILE" 2>/dev/null | awk '{print $1}' || shasum -a 256 "$FILE" | awk '{print $1}')

# Extract text using Tesseract
# Use stderr redirection to suppress Tesseract warnings
OCR_TEXT=$(tesseract "$FILE" - 2>/dev/null || echo "")

# Get OCR data with confidence scores if available
# Format: level, page_num, block_num, par_num, line_num, word_num, left, top, width, height, conf, text
OCR_DATA=$(tesseract "$FILE" - --psm 1 tsv 2>/dev/null || echo "")

# Calculate average confidence from TSV output
AVG_CONF="null"
if [ -n "$OCR_DATA" ]; then
    AVG_CONF=$(echo "$OCR_DATA" | awk -F'\t' 'NR>1 && $11 != "-1" {sum+=$11; count++} END {if(count>0) printf "%.2f", sum/count; else print "null"}')
fi

# Detect if file is a PDF
FILE_TYPE="image"
if file "$FILE" | grep -q "PDF"; then
    FILE_TYPE="pdf"
fi

# Output JSON
# Use jq if available for proper JSON escaping, otherwise use basic escaping
if command -v jq &> /dev/null; then
    jq -n \
        --arg file_path "$FILE" \
        --arg file_type "$FILE_TYPE" \
        --argjson file_size "$FILE_SIZE" \
        --arg file_hash "$FILE_HASH" \
        --arg ocr_text "$OCR_TEXT" \
        --arg confidence "$AVG_CONF" \
        --arg tool "tesseract" \
        --arg tool_version "$(tesseract --version 2>&1 | head -1 | awk '{print $2}')" \
        --arg timestamp "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
        '{
            success: true,
            file_path: $file_path,
            file_type: $file_type,
            file_size: $file_size,
            file_hash: $file_hash,
            ocr_text: $ocr_text,
            confidence_score: ($confidence | tonumber? // null),
            ocr_tool: $tool,
            tool_version: $tool_version,
            processed_at: $timestamp,
            char_count: ($ocr_text | length),
            word_count: ($ocr_text | split(" ") | length)
        }'
else
    # Fallback without jq - basic JSON escaping
    OCR_TEXT_ESCAPED=$(echo "$OCR_TEXT" | sed 's/\\/\\\\/g' | sed 's/"/\\"/g' | sed ':a;N;$!ba;s/\n/\\n/g')

    cat <<EOF
{
  "success": true,
  "file_path": "$FILE",
  "file_type": "$FILE_TYPE",
  "file_size": $FILE_SIZE,
  "file_hash": "$FILE_HASH",
  "ocr_text": "$OCR_TEXT_ESCAPED",
  "confidence_score": $AVG_CONF,
  "ocr_tool": "tesseract",
  "tool_version": "$(tesseract --version 2>&1 | head -1 | awk '{print $2}')",
  "processed_at": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "char_count": ${#OCR_TEXT},
  "word_count": $(echo "$OCR_TEXT" | wc -w | tr -d ' ')
}
EOF
fi
